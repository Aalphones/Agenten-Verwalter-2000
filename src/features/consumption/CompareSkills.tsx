import type { ReactElement } from 'react';
import type { SkillSize } from '@/lib/bindings/SkillSize';
import {
  SKILLS_COLUMN_BEFORE,
  SKILLS_COLUMN_CHANGE,
  SKILLS_COLUMN_DATE,
  SKILLS_COLUMN_LOADS,
  SKILLS_COLUMN_NOW,
  SKILLS_COLUMN_SKILL,
  SKILLS_EMPTY_TEXT,
} from './compareTexts';
import { formatCount, formatDelta, formatTokens } from './formatConsumption';

const DASH = '–';

function dayLabel(date: string): string {
  const parts: string[] = date.split('-');
  return `${parts[2] ?? ''}.${parts[1] ?? ''}.`;
}

function tokensOrDash(value: number | null): string {
  return value === null ? DASH : formatTokens(value);
}

function changeOf(skill: SkillSize): string {
  if (skill.nowTokens === null || skill.beforeTokens === null || skill.beforeTokens <= 0) {
    return DASH;
  }
  return formatDelta((skill.nowTokens - skill.beforeTokens) / skill.beforeTokens);
}

interface CompareSkillsProps {
  skills: readonly SkillSize[];
}

export function CompareSkills({ skills }: CompareSkillsProps): ReactElement {
  if (skills.length === 0) {
    return <p className="consumption__note">{SKILLS_EMPTY_TEXT}</p>;
  }
  return (
    <div className="consumption__table-wrap">
      <table className="consumption__table compare__skills">
        <thead>
          <tr>
            <th>{SKILLS_COLUMN_SKILL}</th>
            <th className="consumption__num">{SKILLS_COLUMN_LOADS}</th>
            <th className="consumption__num">{SKILLS_COLUMN_NOW}</th>
            <th className="consumption__num">{SKILLS_COLUMN_BEFORE}</th>
            <th className="consumption__num">{SKILLS_COLUMN_CHANGE}</th>
            <th className="consumption__num">{SKILLS_COLUMN_DATE}</th>
          </tr>
        </thead>
        <tbody>
          {skills.map((skill: SkillSize): ReactElement => (
            <tr key={skill.name}>
              <td className="consumption__name compare__c-mark">{skill.name}</td>
              <td className="consumption__num" data-label={SKILLS_COLUMN_LOADS}>
                {formatCount(skill.loadsSince)}
              </td>
              <td className="consumption__num" data-label={SKILLS_COLUMN_NOW}>
                {tokensOrDash(skill.nowTokens)}
              </td>
              <td className="consumption__num" data-label={SKILLS_COLUMN_BEFORE}>
                {tokensOrDash(skill.beforeTokens)}
              </td>
              <td className="consumption__num compare__c-effect">{changeOf(skill)}</td>
              <td className="consumption__num" data-label={SKILLS_COLUMN_DATE}>
                {skill.changed === null ? DASH : dayLabel(skill.changed)}
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}
