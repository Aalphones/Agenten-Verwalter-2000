import { useEffect, useRef } from 'react';
import type { PointerEvent as ReactPointerEvent, ReactElement, ReactNode } from 'react';
import { createPortal } from 'react-dom';
import { FOCUSABLE_SELECTOR } from '@/lib/focus';
import './Dialog.css';

interface DialogProps {
  /** `id` der Überschrift im Inhalt; benennt den Dialog für Screenreader. */
  labelledBy: string;
  /** Setzt die Breite (und was sonst das Feld braucht); die Hülle gibt nur die Form vor. */
  className?: string;
  onClose: () => void;
  /** Esc führt woandershin als Schließen, etwa aus einer Unteransicht zurück. */
  onEscape?: () => void;
  children: ReactNode;
}

/** Modale Hülle für Dialoge mittig über der App; Gegenstück zu `Popover` für Inhalte,
 *  die nicht an einem Auslöser hängen. Der Fokus bleibt im Feld und kehrt beim Schließen zurück. */
export function Dialog({
  labelledBy,
  className,
  onClose,
  onEscape,
  children,
}: DialogProps): ReactElement {
  const panelRef = useRef<HTMLElement>(null);
  const onEscapeRef = useRef<() => void>(onEscape ?? onClose);

  // Der Listener-Effekt läuft nur einmal; über die Ref sieht er stets den aktuellen Callback,
  // ohne dass ein neuer Callback pro Render den Fokus erneut auf das erste Element setzt.
  useEffect(() => {
    onEscapeRef.current = onEscape ?? onClose;
  });

  useEffect(() => {
    const panel: HTMLElement | null = panelRef.current;
    if (panel === null) {
      return undefined;
    }
    const previouslyFocused: Element | null = document.activeElement;
    const initialElements = focusableElements(panel);
    (
      initialElements.find((element) => element.hasAttribute('data-autofocus')) ??
      initialElements[0] ??
      panel
    ).focus();

    // Capture-Phase und preventDefault: der Esc-Listener des Chats prüft `defaultPrevented`
    // und pausiert die Session nicht zusätzlich, wenn der Dialog das Esc verbraucht hat.
    function handleKeyDown(event: KeyboardEvent): void {
      if (event.key !== 'Escape' && event.key !== 'Tab') {
        return;
      }
      const panels: NodeListOf<HTMLElement> = document.querySelectorAll('.dialog__panel');
      if (panel === null || panels[panels.length - 1] !== panel) {
        return;
      }
      if (event.key === 'Escape') {
        event.preventDefault();
        onEscapeRef.current();
      } else {
        trapTab(event, panel);
      }
    }

    window.addEventListener('keydown', handleKeyDown, true);
    return (): void => {
      window.removeEventListener('keydown', handleKeyDown, true);
      if (previouslyFocused instanceof HTMLElement && document.contains(previouslyFocused)) {
        previouslyFocused.focus();
      }
    };
  }, []);

  function handleBackdropPointerDown(event: ReactPointerEvent<HTMLDivElement>): void {
    if (event.target === event.currentTarget) {
      onClose();
    }
  }

  return createPortal(
    <div className="dialog" onPointerDown={handleBackdropPointerDown}>
      <section
        ref={panelRef}
        className={`dialog__panel ${className ?? ''}`}
        role="dialog"
        aria-modal="true"
        aria-labelledby={labelledBy}
        tabIndex={-1}
      >
        {children}
      </section>
    </div>,
    document.body,
  );
}

function focusableElements(panel: HTMLElement): HTMLElement[] {
  return Array.from(
    panel.querySelectorAll<HTMLElement>(`${FOCUSABLE_SELECTOR}, details > summary:first-child`),
  ).filter(
    (element: HTMLElement): boolean =>
      !element.matches(':disabled') && element.getClientRects().length > 0,
  );
}

function trapTab(event: KeyboardEvent, panel: HTMLElement): void {
  const elements: HTMLElement[] = focusableElements(panel);
  const first: HTMLElement | undefined = elements[0];
  const last: HTMLElement | undefined = elements[elements.length - 1];
  const active: Element | null = document.activeElement;
  if (first === undefined || last === undefined || active === panel || !panel.contains(active)) {
    event.preventDefault();
    (event.shiftKey ? last : first)?.focus();
  } else if (event.shiftKey && active === first) {
    event.preventDefault();
    last.focus();
  } else if (!event.shiftKey && active === last) {
    event.preventDefault();
    first.focus();
  }
}
