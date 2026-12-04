<script lang="ts">
	import { RangeCalendar as RangeCalendarPrimitive } from "bits-ui";
	import { cn } from "@/lib/utils.js";

	let {
		ref = $bindable(null),
		class: className,
		...restProps
	}: RangeCalendarPrimitive.DayProps = $props();
</script>

<RangeCalendarPrimitive.Day
	bind:ref
	class={cn(
		"flex size-(--cell-size) flex-col items-center justify-center gap-1 rounded-(--cell-radius) p-0 leading-none font-normal tabular-nums whitespace-nowrap select-none",
		"not-data-selected:hover:bg-muted not-data-selected:hover:text-foreground transition-colors duration-150",
		"data-[range-middle]:rounded-none [&[data-today]:not([data-selected]):not([data-outside-month])]:font-medium [&[data-today]:not([data-selected]):not([data-outside-month])]:text-stamp [&[data-today]:not([data-selected]):not([data-outside-month])]:ring-1 [&[data-today]:not([data-selected]):not([data-outside-month])]:ring-stamp/30 [&[data-today]:not([data-selected]):not([data-outside-month])]:ring-inset [&[data-today][data-disabled]]:text-muted-foreground",
		// range Start
		"data-[range-start]:bg-primary data-[range-start]:font-medium data-[range-start]:text-primary-foreground data-[range-start]:hover:bg-primary/90",
		// range End
		"data-[range-end]:bg-primary data-[range-end]:font-medium data-[range-end]:text-primary-foreground data-[range-end]:hover:bg-primary/90",
		// Outside months
		"[&[data-outside-month]:not([data-selected])]:text-muted-foreground [&[data-outside-month]:not([data-selected])]:hover:text-accent-foreground",
		// Disabled
		"data-[disabled]:pointer-events-none data-[disabled]:text-muted-foreground data-[disabled]:opacity-50",
		// Unavailable
		"data-[unavailable]:line-through",
		"dark:data-[range-middle]:hover:bg-accent/0",
		// focus
		"focus-visible:relative focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring",
		// inner spans
		"[&>span]:text-xs [&>span]:opacity-70",
		className
	)}
	{...restProps}
/>
