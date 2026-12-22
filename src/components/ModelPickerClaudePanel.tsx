import type { ReactElement } from 'react';
import { ModelMenuOptions } from '@/components/ModelMenuOptions';
import { ModelMenuRow } from '@/components/ModelMenuRow';
import { useClaudeModels } from '@/features/claude/useClaudeModels';
import type { ModelId } from '@/lib/bindings/ModelId';
import { MODEL_OPTIONS, modelName } from '@/lib/labels';
import type { ModelOption } from '@/lib/labels';
import { useClaudeModelCatalog } from '@/stores/claudeModels';

interface ModelPickerClaudePanelProps {
  selected: ModelId | null;
  recommended: ModelId | null;
  onPick: (model: ModelId) => void;
}

export function ModelPickerClaudePanel({
  selected,
  recommended,
  onPick,
}: ModelPickerClaudePanelProps): ReactElement {
  const status = useClaudeModels();
  const catalog = useClaudeModelCatalog();
  const options: ModelOption[] = catalog.map(({ value, displayName, description }) => ({
    id: value,
    name: displayName,
    hint: description ?? '',
  }));
  const fallback = MODEL_OPTIONS.filter(
    (option: ModelOption): boolean =>
      (option.id === 'opusplan' || status.kind !== 'loaded') &&
      !options.some((entry: ModelOption): boolean => entry.id === option.id),
  );
  options.push(...fallback);
  const savedSelection =
    selected !== null && !options.some((option: ModelOption): boolean => option.id === selected)
      ? selected
      : null;

  return (
    <>
      {status.kind === 'loading' && (
        <p className="model-picker__message" role="status">
          Claude-Modelle werden geladen …
        </p>
      )}
      {status.kind === 'error' && (
        <p className="model-picker__message" role="status">
          <strong>Claude-Modelle konnten nicht geladen werden.</strong> {status.message}
        </p>
      )}
      {savedSelection !== null && (
        <ModelMenuRow
          name={modelName(savedSelection)}
          hint="Gespeicherte Auswahl"
          isRecommended={recommended === savedSelection}
          isChecked
          onPick={(): void => {
            onPick(savedSelection);
          }}
        />
      )}
      <ModelMenuOptions
        options={options}
        provider="claude"
        alwaysVisible={new Set(recommended === null ? [] : [recommended])}
        selected={selected}
        recommended={recommended}
        onPick={onPick}
      />
    </>
  );
}
