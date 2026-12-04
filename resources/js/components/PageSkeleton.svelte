<script lang="ts">
    import { Skeleton } from '@/components/ui/skeleton';
    import type { SkeletonPage } from '@/lib/navigation.svelte';

    interface Props {
        page: SkeletonPage;
    }

    let { page }: Props = $props();
</script>

{#snippet header(actions = 1, back = false)}
    <div class="flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
        <div class="flex flex-col gap-2">
            {#if back}<Skeleton class="mb-2 h-4 w-24" />{/if}
            <Skeleton class="h-7 w-48" />
            <Skeleton class="h-4 w-80 max-w-full" />
        </div>
        <div class="flex gap-2">
            {#each { length: actions } as _, i (i)}<Skeleton class="h-9 w-32" />{/each}
        </div>
    </div>
{/snippet}

{#snippet rows(count: number)}
    <div class="flex flex-col">
        {#each { length: count } as _, i (i)}
            <div class="flex min-h-14 items-center gap-4 border-b px-5 py-3 last:border-b-0">
                <Skeleton class="size-8 shrink-0 rounded-lg" />
                <div class="flex flex-1 flex-col gap-1.5">
                    <Skeleton class="h-4 w-2/5" />
                    <Skeleton class="h-3 w-1/4" />
                </div>
                <Skeleton class="h-4 w-20" />
            </div>
        {/each}
    </div>
{/snippet}

{#snippet panel(count: number, className = '')}
    <section class="flex flex-col rounded-xl border bg-card {className}">
        <div class="flex flex-col gap-1.5 px-5 pt-5 pb-4">
            <Skeleton class="h-4 w-36" />
            <Skeleton class="h-3 w-52" />
        </div>
        <div class="border-t">{@render rows(count)}</div>
    </section>
{/snippet}

{#snippet form(fieldsets: number, className = 'max-w-2xl')}
    <div class="flex flex-col gap-8 rounded-xl border bg-card p-5 sm:p-6 {className}">
        {#each { length: fieldsets } as _, i (i)}
            <div class="flex flex-col gap-4">
                <Skeleton class="h-4 w-28" />
                <div class="grid gap-4 sm:grid-cols-2">
                    {#each { length: 2 } as _, j (j)}
                        <div class="flex flex-col gap-1.5">
                            <Skeleton class="h-4 w-20" />
                            <Skeleton class="h-9 w-full" />
                        </div>
                    {/each}
                </div>
            </div>
        {/each}
        <div class="flex gap-2 border-t pt-6"><Skeleton class="h-9 w-28" /></div>
    </div>
{/snippet}

<div class="contents" aria-busy="true" aria-live="polite">
    {#if page === 'dashboard'}
        {@render header(2)}
        <div class="grid gap-6 lg:grid-cols-3">
            <section class="flex flex-col gap-5 rounded-xl border bg-card p-5 lg:col-span-2">
                <Skeleton class="h-4 w-36" />
                <div class="flex h-40 items-end gap-3">
                    {#each [60, 35, 80, 45, 70, 25, 55] as height, i (i)}
                        <Skeleton class="flex-1" style="height: {height}%" />
                    {/each}
                </div>
            </section>
            <section class="flex flex-col gap-4 rounded-xl border bg-card p-5">
                <Skeleton class="h-4 w-28" />
                {#each { length: 3 } as _, i (i)}<Skeleton class="h-8 w-full" />{/each}
            </section>
        </div>
        <div class="grid gap-6 lg:grid-cols-3">
            {@render panel(5, 'lg:col-span-2')}
            {@render panel(3)}
        </div>
    {:else if page === 'transactions'}
        {@render header()}
        <div class="flex flex-col gap-3">
            <div class="flex flex-col gap-3 lg:flex-row">
                <Skeleton class="h-9 flex-1" />
                <Skeleton class="h-9 lg:w-72" />
            </div>
            <div class="flex flex-wrap gap-2">
                {#each { length: 4 } as _, i (i)}<Skeleton class="h-9 w-36" />{/each}
            </div>
        </div>
        <div class="flex flex-col gap-6">
            {#each [4, 3] as count, i (i)}
                <section class="overflow-hidden rounded-xl border bg-card">
                    <div class="flex h-10 items-center justify-between border-b bg-muted/50 px-4 md:px-5">
                        <Skeleton class="h-4 w-32" />
                        <Skeleton class="h-4 w-20" />
                    </div>
                    {@render rows(count)}
                </section>
            {/each}
        </div>
    {:else if page === 'accounts'}
        {@render header()}
        <div class="grid gap-4 sm:grid-cols-2 xl:grid-cols-3">
            {#each { length: 3 } as _, i (i)}
                <div class="flex flex-col gap-5 rounded-xl border bg-card p-5">
                    <div class="flex items-start gap-3">
                        <Skeleton class="size-9 shrink-0 rounded-lg" />
                        <div class="flex flex-1 flex-col gap-1.5">
                            <Skeleton class="h-4 w-32" />
                            <Skeleton class="h-3 w-44" />
                        </div>
                    </div>
                    <Skeleton class="h-7 w-40" />
                    <Skeleton class="h-4 w-28" />
                    <div class="flex gap-2 border-t pt-3"><Skeleton class="h-8 w-16" /><Skeleton class="h-8 w-20" /></div>
                </div>
            {/each}
        </div>
    {:else if page === 'budgets'}
        {@render header()}
        {#each { length: 2 } as _, i (i)}
            <section class="flex flex-col gap-4 rounded-xl border bg-card p-5">
                <div class="flex flex-col gap-1.5">
                    <Skeleton class="h-4 w-40" />
                    <Skeleton class="h-3 w-52" />
                </div>
                <Skeleton class="h-1.5 w-full rounded-full" />
                <div class="-mx-5 -mb-5 flex flex-col border-t">
                    {#each { length: 3 } as _, j (j)}
                        <div class="flex items-center gap-4 border-b px-5 py-3 last:border-b-0">
                            <Skeleton class="h-4 w-32" />
                            <Skeleton class="h-1.5 flex-1 rounded-full" />
                            <Skeleton class="h-4 w-24" />
                        </div>
                    {/each}
                </div>
            </section>
        {/each}
    {:else if page === 'categories'}
        {@render header()}
        <div class="grid items-start gap-6 lg:grid-cols-2">
            {@render panel(5)}
            {@render panel(3)}
        </div>
    {:else if page === 'rules'}
        {@render header()}
        <div class="overflow-hidden rounded-xl border bg-card">{@render rows(5)}</div>
    {:else if page === 'email_review'}
        {@render header(2)}
        <div class="flex flex-col gap-3">
            {#each { length: 3 } as _, i (i)}
                <div class="flex flex-col gap-4 rounded-xl border bg-card p-5 md:flex-row md:items-start">
                    <Skeleton class="size-4 shrink-0 rounded" />
                    <div class="flex flex-1 flex-col gap-2">
                        <Skeleton class="h-4 w-3/5" />
                        <Skeleton class="h-3 w-2/5" />
                        <Skeleton class="h-9 w-full" />
                    </div>
                    <div class="flex gap-2"><Skeleton class="h-8 w-24" /><Skeleton class="h-8 w-20" /></div>
                </div>
            {/each}
        </div>
    {:else if page === 'integrations'}
        {@render header()}
        {@render panel(2)}
        {@render panel(5)}
    {:else if page === 'sync_run'}
        {@render header(0, true)}
        {@render panel(5)}
    {:else if page === 'transaction_form'}
        {@render header(0, true)}
        <div class="grid items-start gap-6 lg:grid-cols-3">
            {@render form(3, 'lg:col-span-2')}
        </div>
    {:else if page === 'account_form'}
        {@render header(0, true)}
        {@render form(3)}
    {:else if page === 'budget_form'}
        {@render header(0, true)}
        {@render form(2)}
    {:else if page === 'settings'}
        {@render header(0)}
        <div class="flex max-w-2xl flex-col gap-6">
            {@render form(1, '')}
            {@render form(2, '')}
        </div>
    {/if}
</div>
