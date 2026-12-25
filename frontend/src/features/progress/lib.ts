/** Streak lengths worth a celebration (same as the backend). */
export const MILESTONES = [7, 30, 100, 200, 365]

const TITLE_KEYS = [
  'beginner',
  'noteTaker',
  'diligent',
  'meticulous',
  'thrifty',
  'savvy',
  'boss',
  'tycoon',
] as const

/** i18n key suffix of a level's title (`progress.titles.<key>`). */
export function titleKey(level: number): (typeof TITLE_KEYS)[number] {
  const i =
    level <= 1
      ? 0
      : level <= 3
        ? 1
        : level <= 5
          ? 2
          : level <= 8
            ? 3
            : level <= 11
              ? 4
              : level <= 15
                ? 5
                : level <= 20
                  ? 6
                  : 7
  return TITLE_KEYS[i]!
}

export interface Seen {
  level: number
  streak: number
}

export type Celebration = { kind: 'level'; level: number } | { kind: 'streak'; days: number }

/** What changed since `before` that deserves a toast (level first). */
export function celebrations(before: Seen | null, now: Seen): Celebration[] {
  if (!before) return []
  const out: Celebration[] = []
  if (now.level > before.level) out.push({ kind: 'level', level: now.level })
  const m = [...MILESTONES].reverse().find((d) => before.streak < d && now.streak >= d)
  if (m) out.push({ kind: 'streak', days: m })
  return out
}
