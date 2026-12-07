<script lang="ts">
    import { t } from '@/lib/i18n';
    import CircleHelp from '@lucide/svelte/icons/circle-help';
    import { Button } from '@/components/ui/button';
    import { type GuideKey, startPageTour } from '@/lib/tour.svelte';

    interface Props {
        guide: GuideKey;
        title: string;
    }

    let { guide, title }: Props = $props();
</script>

<Button variant="ghost" size="sm" class="text-subtle" onclick={() => startPageTour(guide, title)}>
    <CircleHelp />{t('guide.open')}
</Button>
