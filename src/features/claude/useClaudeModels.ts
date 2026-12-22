import { invoke } from '@tauri-apps/api/core';
import { useEffect, useState } from 'react';
import type { ClaudeModel } from '@/lib/bindings/ClaudeModel';
import { commandErrorText } from '@/lib/errors';
import { useClaudeModelCatalog } from '@/stores/claudeModels';

type CatalogStatus = { kind: 'loading' } | { kind: 'loaded' } | { kind: 'error'; message: string };

/** Der Reiter lädt bei jedem Öffnen. Eine überholte Antwort ändert auch den Namenskatalog nicht. */
export function useClaudeModels(): CatalogStatus {
  const [status, setStatus] = useState<CatalogStatus>({ kind: 'loading' });

  useEffect(() => {
    let isCurrent = true;
    invoke<ClaudeModel[]>('claude_models')
      .then((models: ClaudeModel[]): void => {
        if (isCurrent) {
          useClaudeModelCatalog.setState(models, true);
          setStatus({ kind: 'loaded' });
        }
      })
      .catch((reason: unknown): void => {
        if (isCurrent) {
          setStatus({ kind: 'error', message: commandErrorText(reason) });
        }
      });
    return (): void => {
      isCurrent = false;
    };
  }, []);

  return status;
}
