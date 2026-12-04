<script lang="ts">
    import { Input } from '@/components/ui/input';
    import { cn } from '@/lib/utils';

    interface Props {
        id: string;
        name: string;
        value: string;
        /** Offered below the field, filtered by what's typed. Any other text is still allowed. */
        suggestions: string[];
        limit?: number;
        placeholder?: string;
        required?: boolean;
        /** Accessible name when no visible label points at the input */
        label?: string;
        class?: string;
    }

    let { id, name, value = $bindable(), suggestions, limit = 8, placeholder, required, label, class: className }: Props = $props();

    let open = $state(false);
    let active = $state(-1);

    const matches = $derived.by(() => {
        const query = value.trim().toLowerCase();
        return suggestions
            .filter((suggestion) => suggestion.toLowerCase().includes(query) && suggestion !== value)
            .slice(0, limit);
    });
    const shown = $derived(open && matches.length > 0);

    function pick(suggestion: string) {
        value = suggestion;
        open = false;
        active = -1;
    }

    function onkeydown(event: KeyboardEvent) {
        if ((event.key === 'ArrowDown' || event.key === 'ArrowUp') && matches.length) {
            event.preventDefault();
            open = true;
            const step = event.key === 'ArrowDown' ? 1 : -1;
            active = (active + step + matches.length) % matches.length;
        } else if (event.key === 'Enter' && shown && active >= 0) {
            event.preventDefault();
            pick(matches[active]);
        } else if (event.key === 'Escape' && shown) {
            // Close the list without letting the dialog around it close too.
            event.stopPropagation();
            open = false;
        }
    }
</script>

<div class="relative">
    <Input
        {id}
        {name}
        {placeholder}
        {required}
        aria-label={label}
        bind:value
        role="combobox"
        autocomplete="off"
        aria-autocomplete="list"
        aria-expanded={shown}
        aria-controls={`${id}-suggestions`}
        aria-activedescendant={shown && active >= 0 ? `${id}-suggestion-${active}` : undefined}
        class={className}
        onfocus={() => (open = true)}
        onblur={() => (open = false)}
        oninput={() => {
            open = true;
            active = -1;
        }}
        {onkeydown}
    />
    {#if shown}
        <ul
            id={`${id}-suggestions`}
            role="listbox"
            class="absolute top-full left-0 z-50 mt-1 max-h-60 w-max max-w-sm min-w-full overflow-y-auto rounded-lg border bg-popover p-1 shadow-md"
        >
            {#each matches as suggestion, index (suggestion)}
                <li
                    id={`${id}-suggestion-${index}`}
                    role="option"
                    aria-selected={index === active}
                    class={cn(
                        'cursor-pointer truncate rounded-md px-2.5 py-1.5 font-mono text-xs transition-colors duration-150',
                        index === active ? 'bg-muted text-foreground' : 'text-subtle hover:bg-muted/60',
                    )}
                    title={suggestion}
                    onmousedown={(event) => {
                        // Keep focus in the input so blur doesn't close the list before the pick lands.
                        event.preventDefault();
                        pick(suggestion);
                    }}
                    onmouseenter={() => (active = index)}
                >
                    {suggestion}
                </li>
            {/each}
        </ul>
    {/if}
</div>
