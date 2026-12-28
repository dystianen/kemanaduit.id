// JSON shapes of the backend API (see "Kontrak API" in the plan). Dates: `YYYY-MM-DD`; timestamps: RFC3339.

export type TxKind = 'income' | 'expense'
export type WalletKind = 'cash' | 'bank' | 'ewallet' | 'other'
export type Role = 'owner' | 'member'
export type TxSource = 'telegram' | 'web'
export type InviteStatus = 'valid' | 'expired' | 'used' | 'revoked'
export type Language = 'id' | 'en'

export interface AppConfig {
  bot_username: string
  dev_login: boolean
  /** OAuth client id for "Sign in with Google"; null when not configured. */
  google_client_id?: string | null
  /** Receipt scanning is configured on the server. */
  receipt_scan?: boolean
  /** Web Push public key (VAPID); null when notifications are not configured. */
  vapid_public_key?: string | null
}

export interface GroupSummary {
  id: number
  name: string
  is_personal: boolean
  role: Role
  member_count: number
}

export interface Me {
  id: number
  display_name: string
  telegram_username: string | null
  /** A Telegram account is connected (the bot and reminders work). */
  telegram_linked: boolean
  /** Email of the connected Google account. */
  google_email: string | null
  timezone: string
  /** True: the web app keeps `timezone` in sync with the device; false: picked by hand. */
  timezone_auto: boolean
  period_start_day: number
  /** UI, bot and export language. */
  language: Language
  /** Daily Telegram reminder (only sent when nothing was recorded that day). */
  reminder_enabled: boolean
  /** Local hour 0..23 of the daily reminder. */
  reminder_hour: number
  /** Monday-morning summary of the previous week on Telegram. */
  weekly_summary: boolean
  /** Where reminders and budget alerts go when both Telegram and push are set up. */
  notify_via?: NotifyVia
  /** Finished or skipped the first-run setup guide (missing on older servers = treat as done). */
  onboarded?: boolean
  active_group_id: number
  groups: GroupSummary[]
}

export interface MePatch {
  display_name?: string
  timezone?: string
  timezone_auto?: boolean
  period_start_day?: number
  language?: Language
  reminder_enabled?: boolean
  reminder_hour?: number
  weekly_summary?: boolean
  notify_via?: NotifyVia
}

export type NotifyVia = 'telegram' | 'push' | 'both'

/** Payload passed by the Telegram Login Widget to `data-onauth`. */
export interface TelegramAuthPayload {
  id: number
  first_name: string
  last_name?: string
  username?: string
  photo_url?: string
  auth_date: number
  hash: string
}

export interface Member {
  user_id: number
  display_name: string
  telegram_username: string | null
  role: Role
  joined_at: string
}

export interface Invite {
  token: string
  url: string
  label: string | null
  expires_at: string
}

export interface InvitePreview {
  group_name: string
  inviter_name: string
  status: InviteStatus
}

export interface Wallet {
  id: number
  name: string
  kind: WalletKind
  initial_balance: number
  aliases: string[]
  is_default: boolean
  balance: number
  /** Set aside in this wallet for savings goals. */
  reserved: number
  /** Name of the goal this wallet is the dedicated savings wallet of. */
  savings_goal: string | null
}

/** Money moved between two wallets; not income or expense. */
export interface Transfer {
  id: number
  from_wallet: { id: number; name: string }
  to_wallet: { id: number; name: string }
  amount: number
  /** Amount of the linked fee expense; 0 when there is none. */
  fee: number
  fee_tx_id: number | null
  note: string
  occurred_on: string
  source: 'telegram' | 'web'
  created_by: { id: number; display_name: string }
  created_at: string
}

export interface TransferInput {
  from_wallet_id: number
  to_wallet_id: number
  amount: number
  fee: number
  note: string
  occurred_on: string
}

export interface WalletInput {
  name: string
  kind: WalletKind
  initial_balance: number
  aliases: string[]
  is_default: boolean
}

export interface Category {
  id: number
  name: string
  kind: TxKind
  icon: string
  color: string
  keywords: string[]
  /** Monthly budget (expense categories only); `null` = none. */
  monthly_budget: number | null
}

/** Spending against a category budget in a date range. */
export interface BudgetStatus {
  category_id: number
  name: string
  icon: string
  color: string
  budget: number
  spent: number
}

export interface CategoryInput {
  name: string
  kind: TxKind
  icon?: string
  color?: string
  keywords: string[]
}

export interface CategoryBrief {
  id: number
  name: string
  icon: string
  color: string
}

export interface Tx {
  id: number
  short_id: string
  kind: TxKind
  amount: number
  note: string
  occurred_on: string
  source: TxSource
  category: CategoryBrief | null
  wallet: { id: number; name: string }
  created_by: { id: number; display_name: string }
  created_at: string
}

export interface TxPage {
  items: Tx[]
  next_cursor: string | null
}

export interface TxInput {
  kind: TxKind
  amount: number
  category_id?: number | null
  wallet_id?: number | null
  note: string
  occurred_on?: string
}

/** PATCH body: every field optional; `category_id: null` clears the category. */
export type TxPatch = Partial<TxInput>

export interface TxFilter {
  kind?: TxKind
  category_id?: number
  wallet_id?: number
  created_by?: number
  from?: string
  to?: string
  q?: string
  limit?: number
}

export interface CategoryTotal {
  category_id: number | null
  name: string
  icon: string
  color: string
  total: number
}

export interface WalletBalance {
  id: number
  name: string
  kind: WalletKind
  balance: number
}

export interface Overview {
  income: number
  expense: number
  net: number
  total_balance: number
  wallets: WalletBalance[]
  recent: Tx[]
}

export interface Summary {
  income: number
  expense: number
  net: number
  expense_by_category: CategoryTotal[]
  income_by_category: CategoryTotal[]
}

export interface DailyTotal {
  date: string
  total: number
}

export interface Goal {
  id: number
  name: string
  icon: string
  target_amount: number
  saved_amount: number
  /** `YYYY-MM-DD` or `null`. */
  deadline: string | null
  /** Wallet the money is kept in (see `wallet_mode`), or `null` when tracked on its own. */
  wallet: { id: number; name: string } | null
  wallet_mode: GoalWalletMode | null
  created_at: string
}

/**
 * `earmark`: set aside inside an everyday wallet (saved = deposits).
 * `dedicated`: a wallet only for this goal (saved = its balance; deposits are transfers).
 */
export type GoalWalletMode = 'earmark' | 'dedicated'

export interface GoalInput {
  name: string
  icon?: string
  target_amount: number
  deadline: string | null
  wallet_id: number | null
  wallet_mode: GoalWalletMode | null
}

export interface GoalEntry {
  id: number
  /** Positive = deposit, negative = withdrawal. */
  amount: number
  note: string
  /** Dedicated savings wallet: the transfer that moved the money. */
  transfer_id: number | null
  created_at: string
}

/** `lent` = someone owes you (piutang); `borrowed` = you owe someone (hutang). */
export type DebtDirection = 'lent' | 'borrowed'

export interface DebtPayment {
  id: number
  amount: number
  paid_on: string
  /** Wallet the payment was recorded in; null = not in a wallet. */
  wallet?: { id: number; name: string } | null
}

export interface Debt {
  id: number
  direction: DebtDirection
  person: string
  amount: number
  paid_amount: number
  remaining: number
  settled: boolean
  note: string
  due_on: string | null
  created_at: string
  /** Wallet the money came from / went to when the debt was made. */
  wallet?: { id: number; name: string } | null
  payments: DebtPayment[]
}

export interface DebtInput {
  direction: DebtDirection
  person: string
  amount: number
  note: string
  due_on: string | null
  /** Only on create: also record the money in this wallet. */
  wallet_id?: number | null
}

export interface DebtList {
  totals: { owed_to_you: number; you_owe: number }
  items: Debt[]
}

/** Expense prefilled from a scanned receipt (nothing is saved yet). */
export interface ReceiptScan {
  draft: { amount: number; note: string; occurred_on: string; category_id: number | null } | null
  merchant: string | null
}

/** Answer of "Boleh beli nggak?" (`GET /groups/{gid}/afford`). */
export interface Affordability {
  verdict: 'yes' | 'careful' | 'no'
  reason: 'fits' | 'big_share' | 'goals' | 'over_budget' | 'short' | 'no_balance'
  item: string
  amount: number
  category: { id: number; name: string; icon: string } | null
  balance: number
  /** Part of the balance that is savings (not spendable). */
  savings_locked: number
  daily_spend: number
  days_left: number
  period_end: string
  expected_spend: number
  /** Still to put into savings goals this period; not taken off `free_before`. */
  goals_reserve: number
  goals?: { name: string; icon: string; share: number; deadline: string; overdue: boolean }[]
  debts_due: number
  /** Recurring expenses still due this period. */
  bills_due: number
  free_before: number
  /** Negative = short by that much. */
  free_after: number
  /** Goal money the purchase leaves uncovered (0 = none). */
  goals_short?: number
  budget: { budget: number; spent: number; left_after: number } | null
  no_history: boolean
}

export type Frequency = 'weekly' | 'monthly' | 'yearly'

export interface Recurring {
  id: number
  kind: TxKind
  amount: number
  note: string
  category: CategoryBrief | null
  /** null = the group's main wallet. */
  wallet: { id: number; name: string } | null
  frequency: Frequency
  /** weekly: ISO weekday 1..7; monthly/yearly: day of month (31 = month end). */
  day: number
  month: number | null
  next_on: string
  auto_record: boolean
  /** Days before `next_on` for the Telegram heads-up (0 = none). */
  remind_before: number
  active: boolean
  created_by: number
  created_at: string
  last_recorded_on: string | null
  /** Total payments of an installment plan; null = open-ended. */
  installments: number | null
  /** Payments made before the plan was added here. */
  installments_before: number
  /** Payments made so far (before + recorded). The plan ends itself when all are made. */
  installments_paid: number
}

/** Income and expense of one monthly period. */
export interface PeriodTotals {
  from: string
  to: string
  income: number
  expense: number
}

export interface RecurringInput {
  kind: TxKind
  amount: number
  note: string
  category_id: number | null
  wallet_id: number | null
  frequency: Frequency
  next_on: string
  auto_record: boolean
  remind_before: number
  active: boolean
  installments: number | null
  installments_before: number
}

/** A previewed statement row (see the import flow). */
export interface ImportRow {
  occurred_on: string
  note: string
  amount: number
  kind: TxKind
  category_id: number | null
  /** Same date, kind and amount already recorded. */
  duplicate: boolean
}

export type Insight =
  | { type: 'total_change'; before: number; now: number; pct: number }
  | { type: 'savings'; income: number; expense: number; pct: number }
  | { type: 'overspent'; income: number; expense: number; gap: number }
  | {
      type: 'category_up'
      name: string
      icon: string
      before: number
      now: number
      /** null when the category had nothing before. */
      pct: number | null
    }
  | { type: 'category_down'; name: string; icon: string; before: number; now: number; pct: number }
  | { type: 'top_category'; name: string; icon: string; total: number; share: number }
  | { type: 'habit'; note: string; count: number; total: number }
  | { type: 'weekend'; weekend_avg: number; weekday_avg: number; ratio_x10: number }
  | { type: 'biggest'; note: string; amount: number; date: string; category: string | null }

export interface Insights {
  from: string
  to: string
  prev_from: string
  prev_to: string
  income: number
  expense: number
  items: Insight[]
}

export interface SplitInput {
  note: string
  amount: number
  category_id: number | null
  wallet_id: number | null
  occurred_on: string
  /** The payer takes a share too. */
  include_me: boolean
  /** `amount: null` = an equal part of what is left. */
  people: { name: string; amount: number | null }[]
}

export interface SplitResult {
  transaction: Tx | null
  my_share: number
  debts: Debt[]
}

export type DayState = 'done' | 'off' | 'missed' | 'pending' | 'upcoming'

export interface Progress {
  xp: number
  level: number
  level_xp: number
  next_level_xp: number
  streak: number
  best_streak: number
  today_done: boolean
  day_off_used: boolean
  /** The last 7 days, oldest first. */
  week: { day: string; state: DayState }[]
}

export interface MemberProgress {
  user_id: number
  display_name: string
  level: number
  streak: number
  today_done: boolean
}

export type ChallengeKind = 'category_cap' | 'total_cap' | 'no_spend' | 'save_goal' | 'record_days'

export interface ChallengeOffer {
  kind: ChallengeKind
  category: { id: number; name: string; icon: string } | null
  target: number
  /** Average per week in the 4 weeks before (amount, or days for no_spend). */
  baseline: number
  xp: number
}

export interface Challenge extends ChallengeOffer {
  id: number
  group_id: number
  week_start: string
  week_end: string
  current: number
  status: 'active' | 'won' | 'lost'
  /** A spending cap already went over. */
  over: boolean
}

export interface ChallengeWeek {
  week_start: string
  week_end: string
  current: Challenge | null
  offers: ChallengeOffer[]
  last: Challenge | null
}

export interface MemberWeek {
  user_id: number
  display_name: string
  challenge: Challenge | null
  /** What they recorded in this group this week so far. */
  week_spent: number
  /** Their average weekly spending here over the 4 weeks before. */
  usual_weekly: number
  /** Spending well ahead of their usual pace. */
  ahead_of_pace: boolean
}

export type NotificationKind = 'budget_warn' | 'budget_over' | 'recurring' | 'debt' | 'goal'

/** One entry of the header bell, computed by the server from live data. */
export interface AppNotification {
  key: string
  kind: NotificationKind
  urgent: boolean
  icon: string
  name: string
  amount: number
  limit: number | null
  /** Days until the date; negative = late. */
  days: number | null
  direction: 'lent' | 'borrowed' | null
  tx_kind: 'income' | 'expense' | null
  auto: boolean | null
  read: boolean
}

export interface NotificationFeed {
  items: AppNotification[]
  unread: number
}

/** One transaction read from quick-entry text (`POST /groups/{gid}/quick/parse`). */
export interface QuickItem {
  kind: TxKind
  amount: number
  note: string
  category_id: number | null
  wallet_id: number | null
  /** Word to remember for the category the user picks (only when none was found). */
  keyword: string | null
}

export interface QuickParse {
  items: QuickItem[]
  /** Parts without an amount, as typed. */
  skipped: string[]
}
