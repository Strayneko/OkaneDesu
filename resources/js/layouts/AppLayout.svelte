<script lang="ts">
    import { LANGUAGE, t } from '@/lib/i18n';
    import { Link, page, router } from '@inertiajs/svelte';
    import ArrowLeftRight from '@lucide/svelte/icons/arrow-left-right';
    import Inbox from '@lucide/svelte/icons/inbox';
    import ChevronsUpDown from '@lucide/svelte/icons/chevrons-up-down';
    import CircleHelp from '@lucide/svelte/icons/circle-help';
    import Landmark from '@lucide/svelte/icons/landmark';
    import PiggyBank from '@lucide/svelte/icons/piggy-bank';
    import Languages from '@lucide/svelte/icons/languages';
    import LayoutDashboard from '@lucide/svelte/icons/layout-dashboard';
    import ListFilter from '@lucide/svelte/icons/list-filter';
    import LogOut from '@lucide/svelte/icons/log-out';
    import Moon from '@lucide/svelte/icons/moon';
    import Sun from '@lucide/svelte/icons/sun';
    import RefreshCw from '@lucide/svelte/icons/refresh-cw';
    import Settings from '@lucide/svelte/icons/settings';
    import Tags from '@lucide/svelte/icons/tags';
    import type { Snippet } from 'svelte';
    import Logo from '@/components/Logo.svelte';
    import Notice from '@/components/Notice.svelte';
    import PageSkeleton from '@/components/PageSkeleton.svelte';
    import TutorialDialog from '@/components/TutorialDialog.svelte';
    import * as DropdownMenu from '@/components/ui/dropdown-menu';
    import * as Sidebar from '@/components/ui/sidebar';
    import type { SharedProps } from '@/types';
    import { navigation } from '@/lib/navigation.svelte';

    interface Props {
        children: Snippet;
    }

    let { children }: Props = $props();

    const sections = [
        {
            label: t('nav.money'),
            items: [
                { title: t('nav.overview'), href: '/dashboard', icon: LayoutDashboard },
                { title: t('nav.transactions'), href: '/transactions', icon: ArrowLeftRight },
                { title: t('nav.accounts'), href: '/financial-accounts', icon: Landmark },
                { title: t('nav.budgets'), href: '/budgets', icon: PiggyBank },
            ],
        },
        {
            label: t('nav.automation'),
            items: [
                { title: t('nav.categories'), href: '/categories', icon: Tags },
                { title: t('nav.rules'), href: '/transaction-rules', icon: ListFilter },
                { title: t('nav.email_review'), href: '/email-messages', icon: Inbox, badge: 'review' as const },
                { title: t('nav.gmail_sync'), href: '/integrations', icon: RefreshCw },
            ],
        },
    ];

    const shared = $derived(page.props as unknown as SharedProps);
    const user = $derived(shared.auth.user);
    const path = $derived(page.url.split('?')[0]);

    const TUTORIAL_SEEN = 'tutorial-seen';
    let tutorialOpen = $state(typeof localStorage !== 'undefined' && !localStorage.getItem(TUTORIAL_SEEN));

    let dark = $state(typeof document !== 'undefined' && document.documentElement.classList.contains('dark'));

    function toggleTheme() {
        dark = !dark;
        document.documentElement.classList.toggle('dark', dark);
        localStorage.setItem('theme', dark ? 'dark' : 'light');
    }

    function switchLanguage() {
        localStorage.setItem('lang', LANGUAGE === 'id' ? 'en' : 'id');
        location.reload();
    }

    function closeTutorial() {
        tutorialOpen = false;
        localStorage.setItem(TUTORIAL_SEEN, '1');
    }
</script>

<Sidebar.Provider>
    <Sidebar.Root>
        <Sidebar.Header class="px-4 pt-5 pb-2">
            <Link href="/dashboard" class="flex w-fit items-center rounded-md outline-none focus-visible:ring-2 focus-visible:ring-ring">
                <Logo />
            </Link>
        </Sidebar.Header>
        <Sidebar.Content class="gap-2 px-2">
            {#each sections as section (section.label)}
                <Sidebar.Group class="pt-4">
                    <Sidebar.GroupLabel class="h-6 px-2 text-xs font-normal text-muted-foreground">{section.label}</Sidebar.GroupLabel>
                    <Sidebar.Menu class="gap-0.5">
                        {#each section.items as item (item.href)}
                            <Sidebar.MenuItem>
                                <Sidebar.MenuButton
                                    isActive={path.startsWith(item.href)}
                                    class="h-8 gap-2.5 px-2 text-subtle transition-colors duration-150 hover:text-foreground data-active:text-foreground data-active:shadow-[inset_0_0_0_1px_var(--sidebar-border)] [&_svg]:text-muted-foreground data-active:[&_svg]:text-stamp"
                                >
                                    {#snippet child({ props })}
                                        <Link href={item.href} {...props}>
                                            <item.icon />
                                            <span>{item.title}</span>
                                        </Link>
                                    {/snippet}
                                </Sidebar.MenuButton>
                                {#if item.badge === 'review' && shared.review_count > 0}
                                    <Sidebar.MenuBadge
                                        class="h-5 min-w-5 rounded-md bg-primary/12 px-1.5 font-mono text-xs font-medium text-stamp tabular-nums peer-hover/menu-button:text-stamp peer-data-active/menu-button:text-stamp"
                                        aria-label={t('nav.review_badge', { count: shared.review_count })}
                                    >
                                        {shared.review_count > 99 ? '99+' : shared.review_count}
                                    </Sidebar.MenuBadge>
                                {/if}
                            </Sidebar.MenuItem>
                        {/each}
                    </Sidebar.Menu>
                </Sidebar.Group>
            {/each}
            <Sidebar.Group class="mt-auto pb-2">
                <Sidebar.Menu>
                    <Sidebar.MenuItem>
                        <Sidebar.MenuButton
                            onclick={() => (tutorialOpen = true)}
                            class="h-8 gap-2.5 px-2 text-subtle transition-colors duration-150 hover:text-foreground [&_svg]:text-muted-foreground"
                        >
                            <CircleHelp />
                            <span>{t('nav.how_to_use')}</span>
                        </Sidebar.MenuButton>
                    </Sidebar.MenuItem>
                </Sidebar.Menu>
            </Sidebar.Group>
        </Sidebar.Content>
        <Sidebar.Footer class="border-t border-sidebar-border p-2">
            <DropdownMenu.Root>
                <DropdownMenu.Trigger
                    class="flex w-full items-center gap-2.5 rounded-lg p-1.5 text-left transition-colors duration-150 outline-none hover:bg-sidebar-accent focus-visible:ring-2 focus-visible:ring-ring data-[state=open]:bg-sidebar-accent"
                >
                    <span class="flex size-8 shrink-0 items-center justify-center rounded-lg bg-sidebar-accent text-xs font-medium text-subtle">
                        {user?.name?.slice(0, 1).toUpperCase()}
                    </span>
                    <span class="flex min-w-0 flex-1 flex-col">
                        <span class="truncate text-sm font-medium">{user?.name}</span>
                        <span class="truncate text-xs text-muted-foreground">{user?.email}</span>
                    </span>
                    <ChevronsUpDown class="size-4 shrink-0 text-muted-foreground" />
                </DropdownMenu.Trigger>
                <DropdownMenu.Content side="top" class="[&_svg]:text-muted-foreground">
                    <DropdownMenu.Item class="gap-2.5 px-2 py-1.5" onSelect={() => router.visit('/settings')}>
                        <Settings />{t('nav.settings')}
                    </DropdownMenu.Item>
                    <DropdownMenu.Item class="gap-2.5 px-2 py-1.5" onSelect={toggleTheme}>
                        {#if dark}<Sun />{t('nav.light_mode')}{:else}<Moon />{t('nav.dark_mode')}{/if}
                    </DropdownMenu.Item>
                    <DropdownMenu.Item class="gap-2.5 px-2 py-1.5" onSelect={switchLanguage}>
                        <Languages />{t('nav.switch_language')}
                    </DropdownMenu.Item>
                    <DropdownMenu.Separator />
                    <DropdownMenu.Item class="gap-2.5 px-2 py-1.5" onSelect={() => router.post('/logout')}>
                        <LogOut />{t('nav.log_out')}
                    </DropdownMenu.Item>
                </DropdownMenu.Content>
            </DropdownMenu.Root>
        </Sidebar.Footer>
    </Sidebar.Root>
    <Sidebar.Inset class="bg-background">
        <header class="flex h-14 items-center gap-2 border-b px-4 md:hidden">
            <Sidebar.Trigger />
            <Logo />
        </header>
        <main class="mx-auto flex w-full max-w-6xl flex-1 flex-col gap-8 px-4 py-6 md:px-8 md:py-10">
            {#if navigation.page}
                <PageSkeleton page={navigation.page} />
            {:else}
                {#if shared.status}
                    <Notice>{shared.status}</Notice>
                {/if}
                {@render children()}
            {/if}
        </main>
    </Sidebar.Inset>
</Sidebar.Provider>

<TutorialDialog open={tutorialOpen} onClose={closeTutorial} />
