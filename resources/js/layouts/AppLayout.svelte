<script lang="ts">
    import { Link, page } from '@inertiajs/svelte';
    import ArrowLeftRight from '@lucide/svelte/icons/arrow-left-right';
    import ChartPie from '@lucide/svelte/icons/chart-pie';
    import Landmark from '@lucide/svelte/icons/landmark';
    import LayoutDashboard from '@lucide/svelte/icons/layout-dashboard';
    import ListFilter from '@lucide/svelte/icons/list-filter';
    import LogOut from '@lucide/svelte/icons/log-out';
    import Mail from '@lucide/svelte/icons/mail';
    import PiggyBank from '@lucide/svelte/icons/piggy-bank';
    import Settings from '@lucide/svelte/icons/settings';
    import Tags from '@lucide/svelte/icons/tags';
    import type { Snippet } from 'svelte';
    import * as Sidebar from '@/components/ui/sidebar';
    import type { SharedProps } from '@/types';

    interface Props {
        title: string;
        children: Snippet;
    }

    let { title, children }: Props = $props();

    const nav = [
        { title: 'Dashboard', href: '/dashboard', icon: LayoutDashboard },
        { title: 'Transactions', href: '/transactions', icon: ArrowLeftRight },
        { title: 'Accounts', href: '/financial-accounts', icon: Landmark },
        { title: 'Categories', href: '/categories', icon: Tags },
        { title: 'Rules', href: '/transaction-rules', icon: ListFilter },
        { title: 'Analytics', href: '/analytics', icon: ChartPie },
        { title: 'Budgets', href: '/budgets', icon: PiggyBank },
        { title: 'Integrations', href: '/integrations', icon: Mail },
        { title: 'Settings', href: '/settings', icon: Settings },
    ];

    const user = $derived((page.props as unknown as SharedProps).auth.user);
</script>

<Sidebar.Provider>
    <Sidebar.Root collapsible="icon">
        <Sidebar.Header>
            <span class="px-2 py-1 text-base font-semibold group-data-[collapsible=icon]:hidden">Fintrack</span>
        </Sidebar.Header>
        <Sidebar.Content>
            <Sidebar.Group>
                <Sidebar.Menu>
                    {#each nav as item (item.href)}
                        <Sidebar.MenuItem>
                            <Sidebar.MenuButton isActive={page.url.startsWith(item.href)} tooltipContent={item.title}>
                                {#snippet child({ props })}
                                    <Link href={item.href} {...props}>
                                        <item.icon />
                                        <span>{item.title}</span>
                                    </Link>
                                {/snippet}
                            </Sidebar.MenuButton>
                        </Sidebar.MenuItem>
                    {/each}
                </Sidebar.Menu>
            </Sidebar.Group>
        </Sidebar.Content>
        <Sidebar.Footer>
            <Sidebar.Menu>
                <Sidebar.MenuItem>
                    <div class="truncate px-2 text-xs text-muted-foreground group-data-[collapsible=icon]:hidden">
                        {user?.email}
                    </div>
                </Sidebar.MenuItem>
                <Sidebar.MenuItem>
                    <Sidebar.MenuButton tooltipContent="Log out">
                        {#snippet child({ props })}
                            <Link href="/logout" method="post" as="button" {...props}>
                                <LogOut />
                                <span>Log out</span>
                            </Link>
                        {/snippet}
                    </Sidebar.MenuButton>
                </Sidebar.MenuItem>
            </Sidebar.Menu>
        </Sidebar.Footer>
    </Sidebar.Root>
    <Sidebar.Inset>
        <header class="flex h-14 items-center gap-2 border-b px-4">
            <Sidebar.Trigger />
            <h1 class="text-sm font-medium">{title}</h1>
        </header>
        <main class="flex flex-1 flex-col gap-4 p-4 md:p-6">
            {@render children()}
        </main>
    </Sidebar.Inset>
</Sidebar.Provider>
