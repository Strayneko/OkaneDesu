<script lang="ts">
    import { Form, Link } from '@inertiajs/svelte';
    import { Button } from '@/components/ui/button';
    import { Input } from '@/components/ui/input';
    import { Label } from '@/components/ui/label';
    import AuthLayout from '@/layouts/AuthLayout.svelte';
</script>

<AuthLayout title="Create an account" description="One place for your BCA accounts, spending and balances.">
    <Form
        action="/register"
        method="post"
        resetOnError={['password', 'password_confirmation']}
        class="flex flex-col gap-4"
    >
        {#snippet children({ errors, processing })}
            <div class="grid gap-1.5">
                <Label for="name">Name</Label>
                <Input id="name" name="name" autocomplete="name" required autofocus />
                {#if errors.name}<p class="text-xs text-negative">{errors.name}</p>{/if}
            </div>
            <div class="grid gap-1.5">
                <Label for="email">Email</Label>
                <Input id="email" name="email" type="email" autocomplete="email" required />
                {#if errors.email}<p class="text-xs text-negative">{errors.email}</p>{/if}
            </div>
            <div class="grid gap-1.5">
                <Label for="password">Password</Label>
                <Input id="password" name="password" type="password" autocomplete="new-password" required />
                {#if errors.password}<p class="text-xs text-negative">{errors.password}</p>{/if}
            </div>
            <div class="grid gap-1.5">
                <Label for="password_confirmation">Confirm password</Label>
                <Input
                    id="password_confirmation"
                    name="password_confirmation"
                    type="password"
                    autocomplete="new-password"
                    required
                />
            </div>
            <Button type="submit" class="mt-2 w-full" disabled={processing}>Create account</Button>
        {/snippet}
    </Form>

    {#snippet footer()}
        <span>Already have an account? <Link href="/login" class="text-stamp underline-offset-4 hover:underline">Log in</Link></span>
    {/snippet}
</AuthLayout>
