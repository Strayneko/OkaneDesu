<script lang="ts">
    import { Link } from '@inertiajs/svelte';
    import ChevronLeft from '@lucide/svelte/icons/chevron-left';
    import ChevronRight from '@lucide/svelte/icons/chevron-right';
    import { cn } from '@/lib/utils';
    import type { Paginator } from '@/types';

    interface Props {
        paginator: Paginator<unknown>;
        /** What the items are called, for the summary: "transactions" */
        noun?: string;
    }

    let { paginator, noun = 'results' }: Props = $props();

    // The server's first and last links are previous and next; the rest are page numbers and gaps.
    const pages = $derived(paginator.links.slice(1, -1));
    const step = 'flex h-8 items-center justify-center rounded-lg text-sm transition-colors duration-150 outline-none focus-visible:ring-2 focus-visible:ring-ring';
    const idle = 'text-subtle hover:bg-muted hover:text-foreground';
    const off = 'pointer-events-none text-muted-foreground/50';
</script>

<!-- Inertia's Link caches its href on mount, so remount when filters change the page URLs under preserveState -->
{#key paginator.links}
{#if paginator.total > 0}
    <nav class="flex flex-col items-center justify-between gap-3 sm:flex-row" aria-label="Pagination">
        <p class="text-sm text-subtle">
            Showing <span class="font-mono text-foreground tabular-nums">{paginator.from}–{paginator.to}</span> of
            <span class="font-mono text-foreground tabular-nums">{paginator.total.toLocaleString('id-ID')}</span>
            {noun}
        </p>

        {#if paginator.last_page > 1}
            <div class="flex items-center gap-1">
                {#if paginator.prev_page_url}
                    <Link href={paginator.prev_page_url} class={cn(step, idle, 'gap-1 pr-3 pl-2')} rel="prev">
                        <ChevronLeft class="size-4" />Newer
                    </Link>
                {:else}
                    <span class={cn(step, off, 'gap-1 pr-3 pl-2')} aria-disabled="true"><ChevronLeft class="size-4" />Newer</span>
                {/if}

                <ol class="hidden items-center gap-1 sm:flex">
                    {#each pages as link, index (`${link.page ?? 'gap'}-${index}`)}
                        <li>
                            {#if link.page === null}
                                <span class="flex h-8 w-6 items-center justify-center text-sm text-muted-foreground" aria-hidden="true">…</span>
                            {:else if link.active}
                                <span
                                    class={cn(step, 'min-w-8 bg-primary px-2 font-mono font-medium text-primary-foreground tabular-nums')}
                                    aria-current="page"
                                >
                                    {link.page}
                                </span>
                            {:else}
                                <Link
                                    href={link.url ?? ''}
                                    class={cn(step, idle, 'min-w-8 px-2 font-mono tabular-nums')}
                                    aria-label="Page {link.page}"
                                >
                                    {link.page}
                                </Link>
                            {/if}
                        </li>
                    {/each}
                </ol>
                <span class="px-2 text-sm text-subtle sm:hidden">
                    Page <span class="font-mono text-foreground tabular-nums">{paginator.current_page}</span> of
                    <span class="font-mono tabular-nums">{paginator.last_page}</span>
                </span>

                {#if paginator.next_page_url}
                    <Link href={paginator.next_page_url} class={cn(step, idle, 'gap-1 pr-2 pl-3')} rel="next">
                        Older<ChevronRight class="size-4" />
                    </Link>
                {:else}
                    <span class={cn(step, off, 'gap-1 pr-2 pl-3')} aria-disabled="true">Older<ChevronRight class="size-4" /></span>
                {/if}
            </div>
        {/if}
    </nav>
{/if}
{/key}
