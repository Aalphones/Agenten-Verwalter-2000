import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type { UnlistenFn } from '@tauri-apps/api/event';
import type { CandidateStatus } from '@/lib/bindings/CandidateStatus';
import type { DesignCandidate } from '@/lib/bindings/DesignCandidate';

const CANDIDATES_CHANGED_EVENT = 'design://candidates';

/** Alle Design-Vorschläge, neueste zuerst; mit `status` nur die mit diesem Stand. Die Prüfung gegen
 *  die Bibliothek (`checks`) fehlt hier, sie kommt mit `getDesignCandidate`.
 *  @throws {import('@/lib/bindings/CommandError').CommandError} */
export function listDesignCandidates(status?: CandidateStatus): Promise<DesignCandidate[]> {
  return invoke<DesignCandidate[]>('design_candidates_list', { status: status ?? null });
}

/** Ein Vorschlag, bei offenen mit der Prüfung jeder Operation gegen den heutigen Stand.
 *  @throws {import('@/lib/bindings/CommandError').CommandError} `internal` (gibt es nicht) */
export function getDesignCandidate(id: number): Promise<DesignCandidate> {
  return invoke<DesignCandidate>('design_candidate_get', { id });
}

/** Schreibt die Dateien eines offenen Vorschlags in die Bibliothek.
 *  @throws {import('@/lib/bindings/CommandError').CommandError} `internal` mit einem Satz (nicht
 *    mehr offen, Operation passt nicht mehr, Schreiben gescheitert), `io` */
export function applyDesignCandidate(id: number): Promise<DesignCandidate> {
  return invoke<DesignCandidate>('design_candidate_apply', { id });
}

/** Verwirft einen offenen Vorschlag; die Bibliothek bleibt unverändert.
 *  @throws {import('@/lib/bindings/CommandError').CommandError} `internal` (nicht mehr offen) */
export function rejectDesignCandidate(id: number): Promise<DesignCandidate> {
  return invoke<DesignCandidate>('design_candidate_reject', { id });
}

/** Stellt die Dateien eines übernommenen Vorschlags wieder her.
 *  @throws {import('@/lib/bindings/CommandError').CommandError} `internal` mit einem Satz (nicht
 *    übernommen, Datei seitdem geändert), `io` */
export function revertDesignCandidate(id: number): Promise<DesignCandidate> {
  return invoke<DesignCandidate>('design_candidate_revert', { id });
}

/** Adresse der Vorschau (`preview_path`) im Artefakt-Server: mit den Operationen, solange der
 *  Vorschlag offen ist, sonst die Datei der Bibliothek. Gilt bis zum Ende der App.
 *  @throws {import('@/lib/bindings/CommandError').CommandError} `internal` mit einem Satz (keine
 *    Vorschau, Bibliothek nicht bereit, Server nicht gestartet) */
export function designCandidatePreviewUrl(id: number): Promise<string> {
  return invoke<string>('design_candidate_preview_url', { id });
}

/** Meldet jede Änderung an den Vorschlägen (neu, übernommen, verworfen, zurückgenommen). */
export function onDesignCandidatesChanged(callback: () => void): Promise<UnlistenFn> {
  return listen<null>(CANDIDATES_CHANGED_EVENT, () => {
    callback();
  });
}
