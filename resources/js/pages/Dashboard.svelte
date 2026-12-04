<script lang="ts">
    import * as Card from '@/components/ui/card';
    import AppLayout from '@/layouts/AppLayout.svelte';
</script>

<AppLayout title="Dashboard">
    <Card.Root>
        <Card.Header>
            <Card.Title>Welcome to Fintrack</Card.Title>
            <Card.Description>
                Connect Gmail and add your accounts to start tracking. Balances, spending and sync status will
                appear here.
            </Card.Description>
        </Card.Header>
    </Card.Root>
</AppLayout>
