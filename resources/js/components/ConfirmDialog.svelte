<script lang="ts">
    import { t } from '@/lib/i18n';
    import { Button } from '@/components/ui/button';
    import * as Dialog from '@/components/ui/dialog';

    interface Props {
        open: boolean;
        title: string;
        description: string;
        confirmLabel: string;
        onConfirm: () => void;
        onCancel: () => void;
    }

    let { open, title, description, confirmLabel, onConfirm, onCancel }: Props = $props();
</script>

<Dialog.Root {open} onOpenChange={(next) => !next && onCancel()}>
    <Dialog.Content class="sm:max-w-md">
        <Dialog.Header>
            <Dialog.Title>{title}</Dialog.Title>
            <Dialog.Description>{description}</Dialog.Description>
        </Dialog.Header>
        <Dialog.Footer>
            <Button variant="ghost" onclick={onCancel}>{t('common.cancel')}</Button>
            <Button variant="destructive" onclick={onConfirm}>{confirmLabel}</Button>
        </Dialog.Footer>
    </Dialog.Content>
</Dialog.Root>
