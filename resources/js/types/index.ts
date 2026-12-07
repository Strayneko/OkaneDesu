export interface User {
    id: number;
    name: string;
    email: string;
    /** Set once the person finishes or skips the tour; until then it opens on its own */
    tour_completed_at: string | null;
}

export interface SharedProps {
    name: string;
    status: string | null;
    /** Seconds until another link email can be sent, flashed after each send. */
    resend_in: number | null;
    auth: { user: User | null };
    review_count: number;
    is_demo: boolean;
}

export type AccountKind = 'bank' | 'cash' | 'ewallet';
export type CategoryKind = 'expense' | 'income';
export type TransactionType = 'income' | 'expense' | 'transfer';
export type TransactionStatus = 'confirmed' | 'pending' | 'reversed' | 'refunded';

export interface Account {
    id: number;
    name: string;
    kind: AccountKind;
    bank: string | null;
    account_mask: string | null;
    currency: string;
    opening_balance: string;
    confirmed_balance: string | null;
    confirmed_balance_at: string | null;
    archived_at: string | null;
}

export interface Category {
    id: number;
    name: string;
    kind: CategoryKind;
    color: string | null;
}

export type RuleField = 'counterparty' | 'description' | 'sender';
export type RuleOperator = 'contains' | 'equals' | 'starts_with';

export interface RuleCondition {
    field: RuleField;
    operator: RuleOperator;
    value: string;
}

export interface Rule {
    id: number;
    category_id: number;
    priority: number;
    /** The rule matches when any group does (OR); a group matches when all its conditions do (AND) */
    condition_groups: { conditions: RuleCondition[] }[];
    transaction_type: TransactionType | null;
    /** Matching transactions become this type; null leaves their type alone */
    set_type: TransactionType | null;
    active: boolean;
}

export interface Transaction {
    id: string;
    financial_account_id: number;
    transfer_account_id: number | null;
    /** What lands in the destination, in its currency, when the two accounts differ */
    transfer_amount: string | null;
    category_id: number | null;
    category_source: 'rule' | 'manual' | null;
    kind: TransactionType;
    amount: string;
    fee: string;
    currency: string;
    description: string;
    counterparty: string | null;
    occurred_at: string;
    source: 'email' | 'manual';
    status: TransactionStatus;
}

export interface Budget {
    id: number;
    name: string;
    period_start: string;
    period_end: string;
    currency: string;
}

export interface BudgetLimit {
    category_id: number;
    amount_limit: string;
}

export interface BudgetSummary extends Budget {
    lines: { category_id: number; limit: string; spent: string }[];
    /** Spending in other currencies with no stored rate for its day, left out of the totals */
    unconverted: { currency: string; amount: string }[];
}

export interface Audit {
    id: number;
    action: 'created' | 'updated' | 'deleted';
    changes: Record<string, unknown>;
    created_at: string;
}

export interface PageLink {
    url: string | null;
    label: string;
    /** null for the "..." gap, and for previous/next when there is no such page */
    page: number | null;
    active: boolean;
}

/** One page of a `cursor_paginate` query, as Inertia's InfiniteScroll expects */
export interface CursorPaginator<T> {
    data: T[];
    per_page: number;
    next_cursor: string | null;
    next_page_url: string | null;
    prev_cursor: string | null;
    prev_page_url: string | null;
}

export interface Paginator<T> {
    data: T[];
    current_page: number;
    last_page: number;
    per_page: number;
    links: PageLink[];
    total: number;
    from: number | null;
    to: number | null;
    prev_page_url: string | null;
    next_page_url: string | null;
}

export interface Integration {
    id: number;
    provider: 'gmail';
    email: string;
    status: 'active' | 'revoked' | 'error';
    last_synced_at: string | null;
    last_error: string | null;
    import_period: ImportPeriod;
    /** Inclusive YYYY-MM-DD bounds, set only when `import_period` is `range` */
    import_from: string | null;
    import_until: string | null;
}

export interface IntegrationSender {
    id: number;
    integration_id: number;
    bank: string;
    sender: string;
}

export interface Bank {
    key: string;
    name: string;
    suggested_sender: string;
}

export type ImportPeriod = 'day' | 'week' | 'month' | 'range';

export interface SyncRun {
    id: number;
    integration_id: number;
    kind: 'initial' | 'incremental' | 'resync';
    /** Started by the daily schedule rather than by the user */
    scheduled: boolean;
    status: 'running' | 'succeeded' | 'failed';
    started_at: string;
    finished_at: string | null;
    messages_found: number;
    error: string | null;
}

export interface EmailMessage {
    id: number;
    integration_id: number;
    /** The sync that imported it; null once that run is pruned */
    sync_run_id: number | null;
    gmail_message_id: string;
    thread_id: string | null;
    sender: string;
    bank: string;
    subject: string;
    received_at: string;
    status: 'pending' | 'processed' | 'ignored' | 'duplicate' | 'needs_review' | 'failed';
    error: string | null;
}

/** What could be read from an email waiting for review, to prefill a transaction entered by hand */
export interface TransactionDraft {
    kind: TransactionType | null;
    amount: string | null;
    fee: string | null;
    occurred_at: string | null;
    account_mask: string | null;
    counterparty: string | null;
    description: string | null;
}

export interface ReviewEmail extends EmailMessage {
    draft: TransactionDraft;
}
