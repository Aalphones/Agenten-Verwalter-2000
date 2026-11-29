import type { ReactElement, ReactNode } from 'react';

interface IconProps {
  size?: number | undefined;
}

function Frame({ size = 14, children }: IconProps & { children: ReactNode }): ReactElement {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 14 14"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.5"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      {children}
    </svg>
  );
}

export function RulesIcon({ size }: IconProps): ReactElement {
  return (
    <Frame size={size}>
      <path d="M3 1.5h6l2.5 2.5v8.5H3zM5 6h4.5M5 8.5h4.5M5 11h2.5" />
    </Frame>
  );
}

export function SkillIcon({ size }: IconProps): ReactElement {
  return (
    <Frame size={size}>
      <path d="M7 1.5 8.4 5l3.6.3-2.8 2.3.9 3.6L7 9.3l-3.1 1.9.9-3.6L2 5.3 5.6 5z" />
    </Frame>
  );
}

export function GroupIcon({ group, size }: IconProps & { group: string }): ReactElement {
  if (group === 'anweisungen') {
    return <RulesIcon size={size} />;
  }
  if (group === 'skills') {
    return <SkillIcon size={size} />;
  }
  return <BookIcon size={size} />;
}

export function SearchIcon({ size }: IconProps): ReactElement {
  return (
    <Frame size={size}>
      <circle cx="6" cy="6" r="4" />
      <path d="m9 9 3.5 3.5" />
    </Frame>
  );
}

export function BookIcon({ size }: IconProps): ReactElement {
  return (
    <Frame size={size}>
      <path d="M3 1.5h7.5a1 1 0 0 1 1 1V11a1 1 0 0 1-1 1H3.5A1.5 1.5 0 0 1 2 10.5v-8A1 1 0 0 1 3 1.5zM2 10.5A1.5 1.5 0 0 1 3.5 9h8" />
    </Frame>
  );
}

export function PlusIcon({ size }: IconProps): ReactElement {
  return (
    <Frame size={size}>
      <path d="M7 2.5v9M2.5 7h9" />
    </Frame>
  );
}

export function TrashIcon({ size }: IconProps): ReactElement {
  return (
    <Frame size={size}>
      <path d="M2.5 3.5h9M5 3.5V2h4v1.5M3.5 3.5l.6 8.5h5.8l.6-8.5" />
    </Frame>
  );
}
