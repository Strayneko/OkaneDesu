export interface User {
    id: number;
    name: string;
    email: string;
}

export interface SharedProps {
    name: string;
    status: string | null;
    auth: { user: User | null };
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

export interface Rule {
    id: number;
    category_id: number;
    priority: number;
    field: 'counterparty' | 'description' | 'sender';
    operator: 'contains' | 'equals' | 'starts_with';
    value: string;
    transaction_type: TransactionType | null;
    active: boolean;
}

export interface Transaction {
    id: string;
    financial_account_id: number;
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

export interface Audit {
    id: number;
    action: 'created' | 'updated' | 'deleted';
    changes: Record<string, unknown>;
    created_at: string;
}

export interface Paginator<T> {
    data: T[];
    current_page: number;
    last_page: number;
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
}

export interface SyncRun {
    id: number;
    integration_id: number;
    kind: 'initial' | 'incremental' | 'resync';
    status: 'running' | 'succeeded' | 'failed';
    started_at: string;
    finished_at: string | null;
    messages_found: number;
    error: string | null;
}

export interface EmailMessage {
    id: number;
    integration_id: number;
    sender: string;
    subject: string;
    received_at: string;
    status: 'pending' | 'processed' | 'ignored' | 'duplicate' | 'needs_review' | 'failed';
    error: string | null;
}
