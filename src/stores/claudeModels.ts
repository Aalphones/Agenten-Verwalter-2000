import { create } from 'zustand';
import type { ClaudeModel } from '@/lib/bindings/ClaudeModel';

/** Zuletzt bestätigter Katalog für das Menü und die Beschriftung gewählter Modelle. */
export const useClaudeModelCatalog = create<readonly ClaudeModel[]>(() => []);
