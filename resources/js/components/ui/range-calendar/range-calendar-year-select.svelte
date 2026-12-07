<script lang="ts">
	import { RangeCalendar as RangeCalendarPrimitive } from "bits-ui";
	import * as Select from "@/components/ui/select";
	import { cn, type WithoutChildrenOrChild } from "@/lib/utils.js";

	let {
		ref = $bindable(null),
		class: className,
		value,
		...restProps
	}: WithoutChildrenOrChild<RangeCalendarPrimitive.YearSelectProps> = $props();
</script>

<RangeCalendarPrimitive.YearSelect bind:ref {...restProps}>
	{#snippet child({ props, yearItems, selectedYearItem })}
		<!-- the change handlers only read `target`/`currentTarget.value` from the change it gets, so a picked item stands in for the native event. -->
		<Select.Root
			type="single"
			value={String(value ?? selectedYearItem?.value ?? "")}
			onValueChange={(next) => (props.onchange as ((event: Event) => void) | undefined)?.({ target: { value: next }, currentTarget: { value: next } } as never)}
			disabled={props.disabled as boolean | undefined}
			items={yearItems.map((item) => ({ value: String(item.value), label: item.label }))}
		>
			<Select.Trigger id={props.id as string | undefined} size="sm" class={cn("h-(--cell-size) gap-1 font-medium shadow-none", className)}>
				<Select.Value />
			</Select.Trigger>
			<Select.Content class="max-h-64">
				{#each yearItems as item (item.value)}
					<Select.Item value={String(item.value)} label={item.label} />
				{/each}
			</Select.Content>
		</Select.Root>
	{/snippet}
</RangeCalendarPrimitive.YearSelect>
