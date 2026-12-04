<script lang="ts">
    import { page } from '@inertiajs/svelte';
    import { Button } from '@/components/ui/button';
    import { t } from '@/lib/i18n';
    import type { SharedProps } from '@/types';

    interface Props {
        label: string;
        processing?: boolean;
        class?: string;
    }

    let { label, processing = false, class: className }: Props = $props();

    let remaining = $state(0);

    $effect(() => {
        const seconds = (page.props as unknown as SharedProps).resend_in;
        if (seconds) remaining = seconds;
    });

    $effect(() => {
        if (remaining <= 0) return;
        const tick = setTimeout(() => remaining--, 1000);
        return () => clearTimeout(tick);
    });

    const time = $derived(`${Math.floor(remaining / 60)}:${String(remaining % 60).padStart(2, '0')}`);
</script>

<Button type="submit" class={className} disabled={processing || remaining > 0}>
    {remaining > 0 ? t('common.wait', { label, time }) : label}
</Button>
