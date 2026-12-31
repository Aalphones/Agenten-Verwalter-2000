import type { ReactElement } from 'react';
import { ReconnectIcon } from '@/features/mcp/McpIcons';
import {
  INSPECT_LABEL,
  INSPECT_RUNNING,
  INSTRUCTIONS_TITLE,
  NO_DESCRIPTION,
} from '@/features/mcp/mcpFormTexts';
import { ERROR_BOX_TITLE, NO_TOOLS_TEXT, toolsTitle } from '@/features/mcp/mcpTexts';
import type { McpRowActivity } from '@/features/mcp/useMcpActions';
import './McpToolInspect.css';

const CLOCK = new Intl.DateTimeFormat('de-DE', { hour: '2-digit', minute: '2-digit' });

interface McpToolInspectProps {
  name: string;
  activity: McpRowActivity | undefined;
  liveTools: readonly string[] | null;
  canRefresh: boolean;
  onRefresh: () => void;
}

export function McpToolInspect({
  name,
  activity,
  liveTools,
  canRefresh,
  onRefresh,
}: McpToolInspectProps): ReactElement {
  const probe = activity?.probe ?? null;
  const result = probe?.result;
  const checked = probe !== null && probe.result.error === null ? probe : null;
  const isRefreshing: boolean = activity?.pending === 'probe';
  const names: readonly string[] | null =
    checked?.result.tools.map((tool) => tool.name) ?? liveTools;

  function renderToolChips(): ReactElement | null {
    if (names === null) {
      return null;
    }
    if (names.length === 0) {
      return <p className="mcp-inspect__note">{NO_TOOLS_TEXT}</p>;
    }
    return (
      <ul className="mcp-details__tools">
        {names.map((tool, index) => {
          const description: string | undefined = checked?.result.tools[index]?.description;
          return (
            <li key={tool} className="mcp-details__tool">
              {description === undefined ? (
                tool
              ) : (
                <details>
                  <summary aria-label={`${name}: ${tool}`}>{tool}</summary>
                  <p className="mcp-inspect__tool-text">{description || NO_DESCRIPTION}</p>
                </details>
              )}
            </li>
          );
        })}
      </ul>
    );
  }

  return (
    <div className="mcp-inspect">
      <div className="mcp-inspect__start">
        {names !== null && <strong>{toolsTitle(names.length)}</strong>}
        {checked !== null && (
          <span className="mcp-inspect__note">Stand {CLOCK.format(checked.checkedAt)}</span>
        )}
        <button
          type="button"
          className="mcp-dialog__button mcp-dialog__button--small"
          aria-label={`${name}: ${INSPECT_LABEL}`}
          disabled={!canRefresh}
          onClick={onRefresh}
        >
          <ReconnectIcon isSpinning={isRefreshing} />
          {INSPECT_LABEL}
        </button>
        {isRefreshing && <span role="status">{INSPECT_RUNNING}</span>}
      </div>
      {result?.error && !result.needsLogin && (
        <div className="mcp-inspect__failure" role="alert">
          <strong>{ERROR_BOX_TITLE}</strong>
          <pre className="mcp-inspect__reason">{result.error}</pre>
        </div>
      )}
      {renderToolChips()}
      {checked !== null && checked.result.instructions !== null && (
        <details>
          <summary aria-label={`${name}: ${INSTRUCTIONS_TITLE}`}>{INSTRUCTIONS_TITLE}</summary>
          <p className="mcp-inspect__instructions">{checked.result.instructions}</p>
        </details>
      )}
    </div>
  );
}
