import type { ReactElement, ReactNode } from 'react';
import { ModelMenu } from '@/components/ModelMenu';
import type { ModelMenuWarning } from '@/components/ModelMenuCacheWarning';
import { useModelCacheWarning } from '@/features/promptcache/useModelCacheWarning';
import type { ModelId } from '@/lib/bindings/ModelId';
import type { SessionSummary } from '@/lib/bindings/SessionSummary';
import { MODEL_OPTIONS } from '@/lib/labels';

interface CacheAwareModelMenuProps {
  session: SessionSummary;
  onChange: (model: ModelId) => void;
  onClose: () => void;
  note: string;
  /** Wie bei `ModelMenu`: steht über der Modellliste. */
  leading?: ReactNode;
  align?: 'start' | 'end';
  placement?: 'above' | 'below';
}

/** Das Modell-Menü für Claude-Modelle; warnt, solange ein Modellwechsel einen warmen Cache verwirft. */
export function CacheAwareModelMenu({
  session,
  onChange,
  onClose,
  note,
  leading,
  align = 'start',
  placement = 'above',
}: CacheAwareModelMenuProps): ReactElement {
  const warning: ModelMenuWarning | undefined = useModelCacheWarning(session);
  return (
    <ModelMenu
      options={MODEL_OPTIONS}
      value={session.model}
      onChange={onChange}
      onClose={onClose}
      placement={placement}
      note={note}
      warning={warning}
      leading={leading}
      align={align}
    />
  );
}
