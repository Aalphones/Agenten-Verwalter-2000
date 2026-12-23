import { useId, useState } from 'react';
import type { ReactElement } from 'react';
import { ModelMenuRow } from '@/components/ModelMenuRow';
import { groupModelOptions } from '@/components/modelMenuVersions';
import type { ModelOption } from '@/lib/labels';

interface ModelMenuOptionsProps {
  options: readonly ModelOption[];
  provider: 'claude' | 'codex' | 'gemini';
  alwaysVisible: ReadonlySet<string>;
  selected: string | null;
  recommended: string | null;
  onPick: (id: string) => void;
}

export function ModelMenuOptions({
  options,
  provider,
  alwaysVisible,
  selected,
  recommended,
  onPick,
}: ModelMenuOptionsProps): ReactElement {
  const [expanded, setExpanded] = useState(false);
  const olderId = useId();
  const { current, older } = groupModelOptions(options, provider, alwaysVisible);

  function renderRow(option: ModelOption): ReactElement {
    return (
      <ModelMenuRow
        key={option.id}
        name={option.name}
        hint={option.hint}
        isRecommended={recommended === option.id}
        isChecked={selected === option.id}
        onPick={(): void => {
          onPick(option.id);
        }}
      />
    );
  }

  return (
    <>
      {current.map(renderRow)}
      {older.length > 0 && (
        <>
          <button
            type="button"
            className="model-menu__item model-menu__more"
            aria-expanded={expanded}
            aria-controls={olderId}
            onClick={(): void => {
              setExpanded((open: boolean) => !open);
            }}
          >
            Mehr Modelle
            <svg width="12" height="12" viewBox="0 0 12 12" aria-hidden="true">
              <path d="m3 4.5 3 3 3-3" fill="none" stroke="currentColor" />
            </svg>
          </button>
          <div id={olderId} hidden={!expanded}>
            {expanded && older.map(renderRow)}
          </div>
        </>
      )}
    </>
  );
}
