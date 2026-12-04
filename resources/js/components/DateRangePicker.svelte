<script lang="ts">
    import { t } from '@/lib/i18n';
    import { type CalendarDate, endOfMonth, parseDate, startOfMonth, startOfYear, today } from '@internationalized/date';
    import CalendarRange from '@lucide/svelte/icons/calendar-range';
    import X from '@lucide/svelte/icons/x';
    import type { DateRange } from 'bits-ui';
    import { Button } from '@/components/ui/button';
    import * as Popover from '@/components/ui/popover';
    import { RangeCalendar } from '@/components/ui/range-calendar';
    import { IsMobile } from '@/hooks/is-mobile.svelte';
    import { DATE_LOCALE, TIMEZONE } from '@/lib/format';
    import { cn } from '@/lib/utils';

    interface Props {
        /** Inclusive YYYY-MM-DD bounds, submitted as hidden inputs */
        from: string | null;
        to: string | null;
        fromName?: string;
        toName?: string;
        class?: string;
        /** Called once a range is settled: both ends picked or cleared, with the picker closed */
        onchange?: () => void;
        /** Allow days after today, for plans rather than history */
        future?: boolean;
    }

    let { from, to, fromName = 'from', toName = 'to', class: className, onchange, future = false }: Props = $props();

    const parse = (value: string | null) => (value ? parseDate(value) : undefined);
    // svelte-ignore state_referenced_locally
    let range = $state<DateRange>({ start: parse(from), end: parse(to) });
    let open = $state(false);
    const mobile = new IsMobile();

    const now = today(TIMEZONE);
    // End the visible months on the selection (or today), since future dates can't be picked.
    // svelte-ignore state_referenced_locally
    let placeholder = $state(startOfMonth((range.end ?? now) as CalendarDate).subtract({ months: mobile.current ? 0 : 1 }));
    const presets: { label: string; start: CalendarDate; end: CalendarDate }[] = [
        { label: t('date_range.presets.this_month'), start: startOfMonth(now), end: now },
        { label: t('date_range.presets.last_month'), start: startOfMonth(now.subtract({ months: 1 })), end: endOfMonth(now.subtract({ months: 1 })) },
        { label: t('date_range.presets.last_7_days'), start: now.subtract({ days: 6 }), end: now },
        { label: t('date_range.presets.last_30_days'), start: now.subtract({ days: 29 }), end: now },
        { label: t('date_range.presets.this_year'), start: startOfYear(now), end: now },
    ];

    const short = new Intl.DateTimeFormat(DATE_LOCALE, { day: 'numeric', month: 'short', timeZone: TIMEZONE });
    const long = new Intl.DateTimeFormat(DATE_LOCALE, { day: 'numeric', month: 'short', year: 'numeric', timeZone: TIMEZONE });
    const show = (date: CalendarDate, format: Intl.DateTimeFormat) => format.format(date.toDate(TIMEZONE));

    const label = $derived.by(() => {
        const { start, end } = range;
        if (!start && !end) return null;
        if (start && end) {
            if (start.compare(end) === 0) return show(start as CalendarDate, long);
            const sameYear = start.year === end.year;
            return `${show(start as CalendarDate, sameYear ? short : long)} – ${show(end as CalendarDate, long)}`;
        }
        return start
            ? t('date_range.from', { date: show(start as CalendarDate, long) })
            : t('date_range.until', { date: show(end as CalendarDate, long) });
    });
    const activePreset = $derived(
        presets.find((preset) => range.start?.compare(preset.start) === 0 && range.end?.compare(preset.end) === 0)?.label,
    );

    // svelte-ignore state_referenced_locally
    let settled = `${from ?? ''}|${to ?? ''}`;
    $effect(() => {
        const { start, end } = range;
        if (open || Boolean(start) !== Boolean(end)) return;
        const current = `${start?.toString() ?? ''}|${end?.toString() ?? ''}`;
        if (current === settled) return;
        settled = current;
        onchange?.();
    });

    function pick(start: CalendarDate, end: CalendarDate) {
        range = { start, end };
        open = false;
    }
</script>

<input type="hidden" name={fromName} value={range.start?.toString() ?? ''} />
<input type="hidden" name={toName} value={range.end?.toString() ?? ''} />

<div class={cn('relative flex', className)}>
    <Popover.Root bind:open>
        <Popover.Trigger
            class={cn(
                'flex h-9 w-full min-w-56 items-center gap-2 rounded-lg border border-input bg-transparent pr-9 pl-3 text-left text-sm shadow-xs transition-colors duration-150 outline-none hover:bg-muted/60 focus-visible:ring-2 focus-visible:ring-ring data-[state=open]:ring-2 data-[state=open]:ring-ring dark:bg-input/30',
                !label && 'text-muted-foreground',
            )}
            aria-label={t('date_range.label')}
        >
            <CalendarRange class="size-4 shrink-0 text-muted-foreground" />
            <span class="truncate tabular-nums">{label ?? t('date_range.any')}</span>
        </Popover.Trigger>
        <Popover.Content align="end" collisionPadding={16} class="w-auto max-w-[calc(100vw-2rem)] overflow-hidden p-0">
            <div class="grid sm:flex">
                <ul class="flex min-w-0 gap-1 overflow-x-auto border-b p-2 sm:w-36 sm:shrink-0 sm:flex-col sm:border-r sm:border-b-0">
                    {#each presets as preset (preset.label)}
                        <li>
                            <button
                                type="button"
                                class={cn(
                                    'flex h-8 w-full items-center rounded-md px-2.5 text-sm whitespace-nowrap transition-colors duration-150 outline-none hover:bg-muted focus-visible:ring-2 focus-visible:ring-ring',
                                    activePreset === preset.label ? 'bg-primary/10 font-medium text-stamp' : 'text-subtle',
                                )}
                                onclick={() => pick(preset.start, preset.end)}
                            >
                                {preset.label}
                            </button>
                        </li>
                    {/each}
                </ul>
                <div class="flex min-w-0 flex-col">
                    <RangeCalendar
                        bind:value={range}
                        bind:placeholder
                        locale={DATE_LOCALE}
                        weekStartsOn={1}
                        numberOfMonths={mobile.current ? 1 : 2}
                        maxValue={future ? undefined : now}
                        class="bg-transparent"
                    />
                    <div class="flex items-center justify-between gap-2 border-t px-3 py-2.5">
                        <span class="text-xs text-muted-foreground">
                            {range.start && !range.end ? t('date_range.pick_end') : t('date_range.inclusive')}
                        </span>
                        <Button size="sm" disabled={!range.start} onclick={() => (open = false)}>{t('common.done')}</Button>
                    </div>
                </div>
            </div>
        </Popover.Content>
    </Popover.Root>
    {#if label}
        <button
            type="button"
            class="absolute top-1/2 right-1.5 flex size-6 -translate-y-1/2 items-center justify-center rounded-md text-muted-foreground transition-colors duration-150 outline-none hover:bg-muted hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring"
            aria-label={t('date_range.clear')}
            onclick={() => (range = { start: undefined, end: undefined })}
        >
            <X class="size-3.5" />
        </button>
    {/if}
</div>
