<script lang="ts">
    import { Form, Link } from '@inertiajs/svelte';
    import { Button } from '@/components/ui/button';
    import { Input } from '@/components/ui/input';
    import { Label } from '@/components/ui/label';
    import AuthLayout from '@/layouts/AuthLayout.svelte';
</script>

<AuthLayout title="Create an account" description="Start tracking your finances.">
    <Form
        action="/register"
        method="post"
        resetOnError={['password', 'password_confirmation']}
        class="flex flex-col gap-4"
    >
        {#snippet children({ errors, processing })}
            <div class="grid gap-2">
                <Label for="name">Name</Label>
                <Input id="name" name="name" autocomplete="name" required autofocus />
                {#if errors.name}<p class="text-sm text-destructive">{errors.name}</p>{/if}
            </div>
            <div class="grid gap-2">
                <Label for="email">Email</Label>
                <Input id="email" name="email" type="email" autocomplete="email" required />
                {#if errors.email}<p class="text-sm text-destructive">{errors.email}</p>{/if}
            </div>
            <div class="grid gap-2">
                <Label for="password">Password</Label>
                <Input id="password" name="password" type="password" autocomplete="new-password" required />
                {#if errors.password}<p class="text-sm text-destructive">{errors.password}</p>{/if}
            </div>
            <div class="grid gap-2">
                <Label for="password_confirmation">Confirm password</Label>
                <Input
                    id="password_confirmation"
                    name="password_confirmation"
                    type="password"
                    autocomplete="new-password"
                    required
                />
            </div>
            <Button type="submit" disabled={processing}>Create account</Button>
        {/snippet}
    </Form>

    {#snippet footer()}
        <span>Already registered? <Link href="/login" class="underline">Log in</Link></span>
    {/snippet}
</AuthLayout>
