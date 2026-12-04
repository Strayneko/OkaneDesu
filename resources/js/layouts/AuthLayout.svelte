<script lang="ts">
    import type { Snippet } from 'svelte';
    import { page } from '@inertiajs/svelte';
    import Logo from '@/components/Logo.svelte';
    import Notice from '@/components/Notice.svelte';
    import type { SharedProps } from '@/types';

    interface Props {
        title: string;
        description: string;
        children: Snippet;
        footer: Snippet;
    }

    let { title, description, children, footer }: Props = $props();

    const status = $derived((page.props as unknown as SharedProps).status);
</script>

<main class="flex min-h-svh flex-col items-center justify-center gap-8 bg-background px-4 py-12">
    <Logo />
    <div class="flex w-full max-w-sm flex-col gap-6 rounded-xl border bg-card p-6 shadow-[0_1px_2px_rgb(0_0_0/0.04)] sm:p-8">
        <div class="flex flex-col gap-1">
            <h1 class="text-xl font-medium">{title}</h1>
            <p class="text-sm text-subtle">{description}</p>
        </div>
        {#if status}
            <Notice>{status}</Notice>
        {/if}
        {@render children()}
    </div>
    <p class="text-sm text-subtle">{@render footer()}</p>
</main>
