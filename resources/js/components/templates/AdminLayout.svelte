<script lang="ts">
    import type { Snippet } from 'svelte';
    import { usePage } from '@inertiajs/svelte';

    import Icon from '@/components/atoms/Icon.svelte';
    import Toast from '@/components/molecules/Toast.svelte';
    import AdminSidebar from '@/components/organisms/AdminSidebar.svelte';
    import type { SharedProps } from '@/types';
    import { initials } from '@/lib/format';

    interface Props {
        title: string;
        subtitle?: string;
        children: Snippet;
    }

    let { title, subtitle = '', children }: Props = $props();

    let sidebarOpen = $state(false);

    const page = usePage();
    const shared = $derived(page.props as unknown as SharedProps);
    const user = $derived(shared.auth?.user ?? null);
</script>

<div class="min-h-screen bg-gray-50 text-gray-900 antialiased dark:bg-gray-950 dark:text-gray-100">
    <AdminSidebar isOpen={sidebarOpen} close={() => (sidebarOpen = false)} />

    <div class="lg:pl-64">
        <header class="sticky top-0 z-30 flex h-16 items-center justify-between gap-4 border-b border-gray-200 bg-white/85 px-4 backdrop-blur-lg dark:border-gray-800 dark:bg-gray-950/85 lg:px-8">
            <div class="flex min-w-0 items-center gap-3">
                <button
                    type="button"
                    class="inline-flex h-9 w-9 items-center justify-center rounded-lg border border-gray-200 text-gray-700 lg:hidden dark:border-gray-700 dark:text-gray-200"
                    aria-label="Buka navigasi"
                    onclick={() => (sidebarOpen = true)}
                >
                    <Icon name="menu" class="h-5 w-5" />
                </button>
                <div class="min-w-0">
                    <p class="truncate text-sm font-semibold text-gray-900 dark:text-white">{title}</p>
                    {#if subtitle}
                        <p class="hidden truncate text-xs text-gray-500 sm:block dark:text-gray-400">{subtitle}</p>
                    {/if}
                </div>
            </div>

            <div class="flex shrink-0 items-center gap-2 sm:gap-3">
                <div class="flex items-center gap-2 rounded-lg py-1 pr-1 pl-1">
                    <span class="flex h-8 w-8 items-center justify-center rounded-full bg-primary-600 text-xs font-semibold text-white">
                        {initials(user?.name)}
                    </span>
                    <span class="hidden text-sm font-medium text-gray-800 md:block dark:text-gray-200">{user?.name ?? 'Admin'}</span>
                </div>
            </div>
        </header>

        <main class="px-4 py-6 lg:px-8 lg:py-8">
            {@render children()}
        </main>
    </div>

    <Toast />
</div>
