<script lang="ts">
    import { Form, Link } from '@inertiajs/svelte';
    import { Button } from '@/components/ui/button';
    import { Checkbox } from '@/components/ui/checkbox';
    import { Input } from '@/components/ui/input';
    import { Label } from '@/components/ui/label';
    import AuthLayout from '@/layouts/AuthLayout.svelte';
</script>

<AuthLayout title="Log in" description="Enter your email and password.">
    <Form action="/login" method="post" resetOnError={['password']} class="flex flex-col gap-4">
        {#snippet children({ errors, processing })}
            <div class="grid gap-2">
                <Label for="email">Email</Label>
                <Input id="email" name="email" type="email" autocomplete="email" required autofocus />
                {#if errors.email}<p class="text-sm text-destructive">{errors.email}</p>{/if}
            </div>
            <div class="grid gap-2">
                <Label for="password">Password</Label>
                <Input id="password" name="password" type="password" autocomplete="current-password" required />
                {#if errors.password}<p class="text-sm text-destructive">{errors.password}</p>{/if}
            </div>
            <div class="flex items-center gap-2">
                <Checkbox id="remember" name="remember" value="1" />
                <Label for="remember">Remember me</Label>
            </div>
            <Button type="submit" disabled={processing}>Log in</Button>
        {/snippet}
    </Form>

    {#snippet footer()}
        <span>No account? <Link href="/register" class="underline">Register</Link></span>
    {/snippet}
</AuthLayout>
