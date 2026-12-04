import type { TransactionType } from '@/types';

/** A 4px edge on a transaction row: green for money in, red for money out, blue for a transfer. */
export const kindEdge: Record<TransactionType, string> = {
    income: 'before:bg-positive',
    expense: 'before:bg-negative',
    transfer: 'before:bg-stamp',
};

export const EDGE = 'relative before:absolute before:inset-y-0 before:left-0 before:w-1';
