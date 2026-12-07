<script lang="ts" module>
    // Shared across layout remounts: the tour already opened this step's page, so a redirect can't start a visit loop.
    let visitedFor: number | null = null;
</script>

<script lang="ts">
    import { t } from '@/lib/i18n';
    import { page, router } from '@inertiajs/svelte';
    import { Button } from '@/components/ui/button';
    import { closeTour, tour } from '@/lib/tour.svelte';
    import type { SharedProps } from '@/types';

    const GAP = 12;
    const PAD = 6;
    const EDGE = 16;
    /** How long a step on a newly opened page waits for its element to render before centring the card instead */
    const WAIT_MS = 1500;

    const step = $derived(tour.steps[tour.index]);
    const end = () => closeTour((page.props as unknown as SharedProps).is_demo);
    const last = $derived(tour.index === tour.steps.length - 1);

    let rect = $state<DOMRect | null>(null);
    let searching = $state(false);
    let viewport = $state({ width: 0, height: 0 });
    let cardWidth = $state(0);
    let cardHeight = $state(0);
    let nextButton = $state<HTMLButtonElement | null>(null);

    $effect(() => {
        if (!step) {
            visitedFor = null;
            return;
        }
        const index = tour.index;
        if (location.pathname !== step.page && visitedFor !== index) {
            visitedFor = index;
            router.visit(step.page);
            return;
        }

        const target = step.target;
        // Only a page that just opened can still be rendering; on the same page a missing element won't turn up.
        const wait = index === 0 || tour.steps[index - 1].page !== step.page ? WAIT_MS : 0;
        const started = performance.now();
        let scrolled = false;
        let frame = 0;
        let marked: HTMLElement | null = null;
        rect = null;
        searching = Boolean(target) && wait > 0;

        // Follows the element every frame, so scrolling, resizing and late layout shifts keep the highlight on it.
        const follow = () => {
            const element = target ? document.querySelector<HTMLElement>(`[data-tour~="${CSS.escape(target)}"]`) : null;
            const box = element?.getBoundingClientRect();
            if (element && box && box.width > 0 && box.height > 0) {
                if (marked !== element) {
                    marked?.removeAttribute('data-tour-active');
                    // Lets controls that only show on hover, like a row's delete button, stay visible while highlighted.
                    element.setAttribute('data-tour-active', '');
                    marked = element;
                }
                if (!scrolled) {
                    scrolled = true;
                    element.scrollIntoView({ block: 'center', behavior: matchMedia('(prefers-reduced-motion: reduce)').matches ? 'auto' : 'smooth' });
                }
                rect = box;
                searching = false;
            } else {
                rect = null;
                searching = Boolean(target) && performance.now() - started < wait;
            }
            viewport = { width: innerWidth, height: innerHeight };
            frame = requestAnimationFrame(follow);
        };
        follow();

        return () => {
            cancelAnimationFrame(frame);
            marked?.removeAttribute('data-tour-active');
        };
    });

    $effect(() => {
        if (step && !searching) nextButton?.focus({ preventScroll: true });
    });

    /** Beside a target on the left edge (the sidebar), else below it, else above, else centred at the bottom. */
    const position = $derived.by(() => {
        if (!rect) return null;
        const clampTop = (top: number) => Math.min(Math.max(top, EDGE), viewport.height - cardHeight - EDGE);
        const clampLeft = (left: number) => Math.min(Math.max(left, EDGE), viewport.width - cardWidth - EDGE);

        const right = rect.right + PAD + GAP;
        if (rect.left < viewport.width / 4 && right + cardWidth <= viewport.width - EDGE) {
            return { top: clampTop(rect.top - PAD), left: right };
        }
        const below = rect.bottom + PAD + GAP;
        if (below + cardHeight <= viewport.height - EDGE) return { top: below, left: clampLeft(rect.left - PAD) };
        const above = rect.top - PAD - GAP - cardHeight;
        if (above >= EDGE) return { top: above, left: clampLeft(rect.left - PAD) };
        return { top: viewport.height - cardHeight - EDGE, left: clampLeft((viewport.width - cardWidth) / 2) };
    });

    function next() {
        if (last) end();
        else tour.index++;
    }

    function back() {
        if (tour.index > 0) tour.index--;
    }

    function onkeydown(event: KeyboardEvent) {
        if (!step) return;
        if (event.key === 'Escape') end();
        else if (event.key === 'ArrowRight') next();
        else if (event.key === 'ArrowLeft') back();
        else return;
        event.preventDefault();
    }
</script>

<svelte:window {onkeydown} />

{#if step}
    <!-- Blocks the page while the tour runs; the card's buttons drive it. -->
    <div class="fixed inset-0 z-[60]">
        {#if rect}
            <div
                class="pointer-events-none fixed rounded-lg outline-2 outline-stamp transition-all duration-300 ease-out motion-reduce:transition-none"
                style:top="{rect.top - PAD}px"
                style:left="{rect.left - PAD}px"
                style:width="{rect.width + PAD * 2}px"
                style:height="{rect.height + PAD * 2}px"
                style:box-shadow="0 0 0 9999px rgb(0 0 0 / 0.55)"
            ></div>
        {:else}
            <div class="fixed inset-0 bg-black/55"></div>
        {/if}

        {#if !searching}
            <div
                role="dialog"
                aria-modal="true"
                aria-labelledby="tour-heading"
                aria-describedby="tour-body"
                bind:clientWidth={cardWidth}
                bind:clientHeight={cardHeight}
                class={[
                    'fixed flex w-80 max-w-[calc(100vw-2rem)] flex-col gap-3 rounded-xl bg-card p-4 shadow-[0_8px_24px_rgb(0_0_0/0.12)] ring-1 ring-foreground/10',
                    position ? 'transition-[top,left] duration-300 ease-out motion-reduce:transition-none' : 'top-1/2 left-1/2 -translate-x-1/2 -translate-y-1/2',
                ]}
                style:top={position ? `${position.top}px` : undefined}
                style:left={position ? `${position.left}px` : undefined}
            >
                <div class="flex flex-col gap-1">
                    <p class="font-mono text-xs text-muted-foreground tabular-nums">
                        {t('tutorial.step', { current: tour.index + 1, total: tour.steps.length })}
                    </p>
                    <h2 id="tour-heading" class="text-[15px] font-medium">{step.heading}</h2>
                    <p id="tour-body" class="text-sm text-subtle">{step.body}</p>
                </div>

                <div class="h-1 overflow-hidden rounded-full bg-muted" aria-hidden="true">
                    <div class="h-full rounded-full bg-primary transition-[width] duration-300" style:width="{((tour.index + 1) / tour.steps.length) * 100}%"></div>
                </div>

                <div class="flex items-center justify-between gap-2">
                    <Button variant="ghost" size="sm" class="-ml-2 text-subtle" onclick={end}>{t('tutorial.skip')}</Button>
                    <div class="flex gap-2">
                        {#if tour.index > 0}
                            <Button variant="outline" size="sm" onclick={back}>{t('tutorial.back')}</Button>
                        {/if}
                        <Button size="sm" bind:ref={nextButton} onclick={next}>{last ? t('tutorial.finish') : t('tutorial.next')}</Button>
                    </div>
                </div>
            </div>
        {/if}
    </div>
{/if}
