<script lang="ts">
    import { Form, Link } from '@inertiajs/svelte';
    import { Button } from '@/components/ui/button';
    import { Checkbox } from '@/components/ui/checkbox';
    import { Input } from '@/components/ui/input';
    import { Label } from '@/components/ui/label';
    import AuthLayout from '@/layouts/AuthLayout.svelte';
</script>

<AuthLayout title="Log in" description="Pick up where your ledger left off.">
    <Form action="/login" method="post" resetOnError={['password']} class="flex flex-col gap-4">
        {#snippet children({ errors, processing })}
            <div class="grid gap-1.5">
                <Label for="email">Email</Label>
                <Input id="email" name="email" type="email" autocomplete="email" required autofocus />
                {#if errors.email}<p class="text-xs text-negative">{errors.email}</p>{/if}
            </div>
            <div class="grid gap-1.5">
                <Label for="password">Password</Label>
                <Input id="password" name="password" type="password" autocomplete="current-password" required />
                {#if errors.password}<p class="text-xs text-negative">{errors.password}</p>{/if}
            </div>
            <div class="flex items-center gap-2">
                <Checkbox id="remember" name="remember" value="1" />
                <Label for="remember">Remember me</Label>
            </div>
            <Button type="submit" class="mt-2 w-full" disabled={processing}>Log in</Button>
        {/snippet}
    </Form>

    {#snippet footer()}
        <span>New to OkaneDesu? <Link href="/register" class="text-stamp underline-offset-4 hover:underline">Create an account</Link></span>
    {/snippet}
</AuthLayout>
