import { useEffect, useState } from 'react';
import type { ProjectSummary } from '@/lib/bindings/ProjectSummary';
import { listProjects } from '@/lib/projects';

/** Namen der Vorhaben nach Kennung, damit eine Zeile sagt, aus welchem Vorhaben der Vorschlag kam.
 *  Fehlt ein Name (Vorhaben archiviert oder Laden gescheitert), zeigt die Zeile ihn nicht. */
export function useProjectNames(): ReadonlyMap<string, string> {
  const [names, setNames] = useState<ReadonlyMap<string, string>>(new Map());

  useEffect(() => {
    let isActive = true;
    listProjects()
      .then((projects: ProjectSummary[]) => {
        if (isActive) {
          setNames(new Map(projects.map((project: ProjectSummary) => [project.id, project.name])));
        }
      })
      .catch((reason: unknown) => {
        console.error('Vorhaben-Namen nicht geladen', reason);
      });
    return (): void => {
      isActive = false;
    };
  }, []);

  return names;
}
