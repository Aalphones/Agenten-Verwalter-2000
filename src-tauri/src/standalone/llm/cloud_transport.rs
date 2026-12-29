use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use ureq::unversioned::resolver::DefaultResolver;
use ureq::unversioned::transport::{
    Buffers, ConnectionDetails, Connector, DefaultConnector, NextTimeout, Transport,
};
use ureq::{Agent, Error, Timeout};

use super::CONNECT_TIMEOUT;

const DEFAULT_TIMEOUT_SECONDS: u64 = 600;
const RESPONSE_TIMEOUT_ENV: &str = "VERWALTER_CLOUD_RESPONSE_TIMEOUT_SECONDS";
const READ_TIMEOUT_ENV: &str = "VERWALTER_CLOUD_READ_TIMEOUT_SECONDS";
const CANCEL_POLL: Duration = Duration::from_secs(1);

pub(super) struct Timeouts {
    pub response: Duration,
    pub read: Duration,
}

impl Timeouts {
    pub fn from_env() -> Self {
        Self {
            response: timeout_from_env(RESPONSE_TIMEOUT_ENV),
            read: timeout_from_env(READ_TIMEOUT_ENV),
        }
    }

    pub fn agent(&self, headers_received: Arc<AtomicBool>, cancel: Arc<AtomicBool>) -> Agent {
        let config = Agent::config_builder()
            .https_only(true)
            .max_redirects(0)
            .max_idle_connections(0)
            .http_status_as_error(false)
            .timeout_connect(Some(CONNECT_TIMEOUT))
            .timeout_recv_response(Some(self.response))
            .build();
        let connector = DefaultConnector::new().chain(IdleConnector {
            read: self.read,
            headers_received,
            cancel,
        });
        Agent::with_parts(config, connector, DefaultResolver::default())
    }
}

fn timeout_from_env(name: &str) -> Duration {
    let seconds = std::env::var(name)
        .ok()
        .and_then(|value| value.trim().parse::<u32>().ok())
        .filter(|seconds| *seconds > 0)
        .map_or(DEFAULT_TIMEOUT_SECONDS, u64::from);
    Duration::from_secs(seconds)
}

pub(super) fn is_read_timeout(error: &io::Error) -> bool {
    error.kind() == io::ErrorKind::TimedOut
        || error
            .get_ref()
            .and_then(|source| source.downcast_ref::<Error>())
            .is_some_and(|source| matches!(source, Error::Timeout(Timeout::RecvBody)))
}

#[derive(Debug)]
struct IdleConnector {
    read: Duration,
    headers_received: Arc<AtomicBool>,
    cancel: Arc<AtomicBool>,
}

impl Connector<Box<dyn Transport>> for IdleConnector {
    type Out = IdleTransport;

    fn connect(
        &self,
        _: &ConnectionDetails<'_>,
        chained: Option<Box<dyn Transport>>,
    ) -> Result<Option<Self::Out>, Error> {
        Ok(chained.map(|inner| IdleTransport {
            inner,
            read: self.read,
            headers_received: Arc::clone(&self.headers_received),
            cancel: Arc::clone(&self.cancel),
        }))
    }
}

#[derive(Debug)]
struct IdleTransport {
    inner: Box<dyn Transport>,
    read: Duration,
    headers_received: Arc<AtomicBool>,
    cancel: Arc<AtomicBool>,
}

impl Transport for IdleTransport {
    fn buffers(&mut self) -> &mut dyn Buffers {
        self.inner.buffers()
    }

    fn transmit_output(&mut self, amount: usize, timeout: NextTimeout) -> Result<(), Error> {
        self.inner.transmit_output(amount, timeout)
    }

    fn await_input(&mut self, timeout: NextTimeout) -> Result<bool, Error> {
        // ureq's recv-body deadline covers the entire body. Bound each blocking read instead.
        let idle = self.read.into();
        let timeout = if self.headers_received.load(Ordering::Relaxed) && idle < timeout.after {
            NextTimeout {
                after: idle,
                reason: Timeout::RecvBody,
            }
        } else {
            timeout
        };
        let started = Instant::now();
        loop {
            if self.cancel.load(Ordering::Relaxed) {
                return Err(io::Error::from(io::ErrorKind::ConnectionAborted).into());
            }
            let remaining = timeout.after.saturating_sub(started.elapsed());
            if remaining.is_zero() {
                return Err(Error::Timeout(timeout.reason));
            }
            let poll = NextTimeout {
                after: remaining.min(CANCEL_POLL).into(),
                reason: timeout.reason,
            };
            match self.inner.await_input(poll) {
                Err(Error::Timeout(_)) => {}
                result => return result,
            }
        }
    }

    fn is_open(&mut self) -> bool {
        self.inner.is_open()
    }

    fn is_tls(&self) -> bool {
        self.inner.is_tls()
    }
}
