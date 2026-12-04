<script lang="ts">
    import { t } from '@/lib/i18n';
    import { type CalendarDate, parseDate } from '@internationalized/date';
    import CalendarDays from '@lucide/svelte/icons/calendar-days';
    import { Button } from '@/components/ui/button';
    import { Calendar } from '@/components/ui/calendar';
    import { Input } from '@/components/ui/input';
    import * as Popover from '@/components/ui/popover';
    import { DATE_LOCALE, TIMEZONE, toLocalInput } from '@/lib/format';
    import { cn } from '@/lib/utils';

    interface Props {
        id: string;
        name: string;
        /** A `datetime-local` style value in WIB: YYYY-MM-DDTHH:mm, or empty for no date yet */
        value: string;
        invalid?: boolean;
    }

    let { id, name, value, invalid = false }: Props = $props();

    // svelte-ignore state_referenced_locally
    let date = $state<CalendarDate | undefined>(value ? parseDate(value.slice(0, 10)) : undefined);
    // svelte-ignore state_referenced_locally
    let time = $state(value.slice(11, 16));
    let open = $state(false);

    const combined = $derived(date ? `${date.toString()}T${time || '00:00'}` : '');
    const label = $derived(
        date
            ? new Intl.DateTimeFormat(DATE_LOCALE, { weekday: 'long', day: 'numeric', month: 'long', year: 'numeric', timeZone: TIMEZONE }).format(
                  date.toDate(TIMEZONE),
              )
            : null,
    );

    function now() {
        const current = toLocalInput(new Date());
        date = parseDate(current.slice(0, 10));
        time = current.slice(11, 16);
    }
</script>

<input type="hidden" {name} value={combined} />

<div class="flex gap-2">
    <Popover.Root bind:open>
        <Popover.Trigger
            {id}
            aria-invalid={invalid || undefined}
            class={cn(
                'flex h-9 min-w-0 flex-1 items-center gap-2 rounded-lg border border-input bg-transparent px-3 text-left text-sm shadow-xs transition-colors duration-150 outline-none hover:bg-muted/60 focus-visible:ring-2 focus-visible:ring-ring aria-invalid:border-negative data-[state=open]:ring-2 data-[state=open]:ring-ring dark:bg-input/30',
                !label && 'text-muted-foreground',
            )}
        >
            <CalendarDays class="size-4 shrink-0 text-muted-foreground" />
            <span class="truncate">{label ?? t('date_time.pick')}</span>
        </Popover.Trigger>
        <Popover.Content align="start" class="w-auto overflow-hidden p-0">
            <Calendar
                type="single"
                bind:value={date}
                locale={DATE_LOCALE}
                weekStartsOn={1}
                captionLayout="dropdown"
                preventDeselect
                onValueChange={() => (open = false)}
                class="bg-transparent"
            />
            <div class="flex items-center gap-2 border-t px-3 py-2.5">
                <Button variant="outline" size="sm" onclick={now}>{t('date_time.now')}</Button>
            </div>
        </Popover.Content>
    </Popover.Root>
    <Input type="time" bind:value={time} aria-label={t('date_time.time')} class="w-32 shrink-0 font-mono tabular-nums" required />
</div>
