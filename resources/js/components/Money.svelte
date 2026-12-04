<script lang="ts">
    import { cn } from '@/lib/utils';
    import { money } from '@/lib/format';

    interface Props {
        amount: string | number;
        currency?: string;
        /** in: money received, out: money spent, move: a transfer between your own accounts */
        direction?: 'in' | 'out' | 'move';
        class?: string;
    }

    let { amount, currency = 'IDR', direction, class: className }: Props = $props();

    const value = $derived(Number(amount));
    const sign = $derived(direction === 'in' ? '+' : direction === 'out' || (!direction && value < 0) ? '−' : '');
    const tone = $derived(direction === 'in' ? 'text-positive' : direction === 'move' ? 'text-subtle' : '');
</script>

<span class={cn('tabular-nums whitespace-nowrap', tone, className)}>{sign}{money(Math.abs(value), currency)}</span>
