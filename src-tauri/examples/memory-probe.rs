//! Misst einmal Zusage, Auslagerung und `memory_details`-Dauer ohne App. Aufruf:
//! `cargo run --manifest-path src-tauri/Cargo.toml --example memory-probe`.
#[cfg(any(windows, target_os = "linux"))]
fn main() {
    let Some((snapshot, elapsed, details)) = verwalter_lib::memory::probe_once() else {
        println!("Messung nicht möglich");
        return;
    };
    let mib = |bytes: u64| bytes / 1024 / 1024;
    println!(
        "zusage {} MiB von {} MiB ({} %) · ram {} MiB · ausgelagert {} MiB (gemessen: {}) · stufe {:?}",
        mib(snapshot.commit_bytes),
        mib(snapshot.limit_bytes),
        snapshot.percent,
        mib(snapshot.ram_used_bytes),
        mib(snapshot.swap_used_bytes),
        snapshot.swap_measured,
        snapshot.level
    );
    let sum: u64 = details.app.bytes + details.programs.iter().map(|p| p.bytes).sum::<u64>();
    println!(
        "details {} ms · rest {} MiB · verwalter {} MiB · top5 {} MiB",
        elapsed.as_millis(),
        mib(details.rest_bytes),
        mib(details.app.bytes),
        mib(sum - details.app.bytes)
    );
}
#[cfg(not(any(windows, target_os = "linux")))]
fn main() {}
