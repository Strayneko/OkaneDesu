<script lang="ts" module>
    export interface SelectItem<T extends string = string> {
        value: T;
        label: string;
        disabled?: boolean;
    }
</script>

<script lang="ts" generics="T extends string">
    import { tick } from 'svelte';
    import * as Select from '@/components/ui/select';
    import { cn } from '@/lib/utils';

    interface Props {
        items: SelectItem<T>[];
        value?: T;
        name?: string;
        id?: string;
        class?: string;
        size?: 'sm' | 'default';
        required?: boolean;
        disabled?: boolean;
        'aria-label'?: string;
        /** Runs once the form's hidden input holds the new value */
        onchange?: (value: T) => void;
    }

    let {
        items,
        value = $bindable(),
        name,
        id,
        class: className,
        size = 'default',
        required,
        disabled,
        'aria-label': ariaLabel,
        onchange,
    }: Props = $props();

    // bits-ui treats "" as nothing picked, but our "" options are real choices like "All accounts", so show their label.
    const placeholder = $derived(items.find((item) => item.value === '')?.label);
</script>

<Select.Root
    type="single"
    bind:value={() => value ?? '', (next) => (value = next as T)}
    {items}
    {name}
    {required}
    {disabled}
    onValueChange={(next) => onchange && tick().then(() => onchange(next as T))}
>
    <Select.Trigger {id} {size} aria-label={ariaLabel} class={cn('min-w-0', className)}>
        <Select.Value {placeholder} />
    </Select.Trigger>
    <Select.Content>
        {#each items as item (item.value)}
            <Select.Item value={item.value} label={item.label} disabled={item.disabled} />
        {/each}
    </Select.Content>
</Select.Root>
