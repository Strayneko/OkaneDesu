<script lang="ts">
    import type { Snippet } from 'svelte';
    import * as Card from '@/components/ui/card';

    interface Props {
        title: string;
        description: string;
        children: Snippet;
        footer: Snippet;
    }

    let { title, description, children, footer }: Props = $props();
</script>

<main class="flex min-h-svh items-center justify-center bg-muted/40 px-4">
    <Card.Root class="w-full max-w-sm">
        <Card.Header>
            <Card.Title class="text-xl">{title}</Card.Title>
            <Card.Description>{description}</Card.Description>
        </Card.Header>
        <Card.Content>
            {@render children()}
        </Card.Content>
        <Card.Footer class="justify-center text-sm text-muted-foreground">
            {@render footer()}
        </Card.Footer>
    </Card.Root>
</main>
