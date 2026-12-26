<script lang="ts">
    import { Link, usePage } from '@inertiajs/svelte';
    import { router } from '@inertiajs/svelte';
    import { Sidebar, SidebarGroup } from 'flowbite-svelte';

    import Icon from '@/components/atoms/Icon.svelte';
    import { initials } from '@/lib/format';
    import type { SharedProps } from '@/types';

    interface Props {
        isOpen: boolean;
        close: () => void;
    }

    let { isOpen, close }: Props = $props();

    const page = usePage();
    const shared = $derived(page.props as unknown as SharedProps);
    const user = $derived(shared.auth?.user ?? null);
    const appName = $derived(shared.name ?? 'Portofolio');
    const path = $derived(page.url.split('?')[0]);

    const groups = [
        {
            label: 'Utama',
            items: [
                { href: '/dashboard', label: 'Dashboard', icon: 'dashboard' },
                { href: '/profile', label: 'Profil', icon: 'user' },
            ],
        },
        {
            label: 'Konten',
            items: [
                { href: '/experiences', label: 'Pengalaman', icon: 'briefcase' },
                { href: '/projects', label: 'Proyek', icon: 'folder' },
                { href: '/skills/categories', label: 'Kategori Keterampilan', icon: 'layers' },
                { href: '/skills/tools', label: 'Tools', icon: 'code' },
                { href: '/educations', label: 'Pendidikan', icon: 'graduation' },
                { href: '/certifications', label: 'Sertifikasi', icon: 'badge-check' },
                { href: '/contacts', label: 'Kontak', icon: 'globe' },
            ],
        },
        {
            label: 'Komunikasi',
            items: [{ href: '/inquiries', label: 'Kotak Masuk', icon: 'inbox' }],
        },
    ];

    function isActive(href: string): boolean {
        if (href === '/dashboard') return path === '/dashboard' || path === '/admin';
        return path === href || path.startsWith(`${href}/`);
    }

    function logout() {
        router.post('/logout');
    }
</script>

<Sidebar
    {isOpen}
    closeSidebar={close}
    breakpoint="lg"
    position="fixed"
    ariaLabel="Navigasi administrasi"
    class="!h-screen border-r border-gray-200 dark:border-gray-800"
>
    <div class="flex h-full flex-col">
        <Link href="/dashboard" onclick={close} class="mb-6 flex items-center gap-2.5 px-2">
            <span class="flex h-9 w-9 items-center justify-center rounded-xl bg-gray-900 text-sm font-bold text-white dark:bg-white dark:text-gray-900">
                {appName.slice(0, 1).toUpperCase()}
            </span>
            <span class="min-w-0">
                <span class="block truncate text-sm font-semibold text-gray-900 dark:text-white">{appName}</span>
                <span class="block text-[11px] font-medium tracking-wide text-gray-500 uppercase dark:text-gray-400">Administrasi</span>
            </span>
        </Link>

        <div class="flex-1 space-y-5 overflow-y-auto">
            {#each groups as group}
                <SidebarGroup class="space-y-1">
                    <p class="mb-1 px-2 text-[11px] font-semibold tracking-[0.14em] text-gray-400 uppercase dark:text-gray-500">
                        {group.label}
                    </p>
                    <ul class="space-y-1">
                        {#each group.items as item}
                            <li>
                                <Link
                                    href={item.href}
                                    onclick={close}
                                    class="flex items-center gap-3 rounded-lg px-2.5 py-2 text-sm font-medium transition {isActive(item.href)
                                        ? 'bg-primary-50 text-primary-700 dark:bg-primary-950 dark:text-primary-200'
                                        : 'text-gray-700 hover:bg-gray-100 dark:text-gray-300 dark:hover:bg-gray-800'}"
                                >
                                    <Icon name={item.icon} class="h-[18px] w-[18px]" />
                                    <span class="truncate">{item.label}</span>
                                </Link>
                            </li>
                        {/each}
                    </ul>
                </SidebarGroup>
            {/each}
        </div>

        <div class="mt-4 border-t border-gray-200 pt-4 dark:border-gray-800">
            <div class="flex items-center gap-3 rounded-xl bg-white p-2.5 shadow-xs ring-1 ring-gray-200 dark:bg-gray-900 dark:ring-gray-700">
                <span class="flex h-9 w-9 shrink-0 items-center justify-center rounded-full bg-primary-600 text-xs font-semibold text-white">
                    {initials(user?.name)}
                </span>
                <div class="min-w-0 flex-1">
                    <p class="truncate text-sm font-medium text-gray-900 dark:text-white">{user?.name ?? 'Administrator'}</p>
                    <p class="truncate text-[11px] text-gray-500 dark:text-gray-400">{user?.email ?? ''}</p>
                </div>
                <button
                    type="button"
                    class="inline-flex h-8 w-8 items-center justify-center rounded-lg text-gray-500 transition hover:bg-red-50 hover:text-red-600 dark:text-gray-400 dark:hover:bg-red-950"
                    aria-label="Keluar"
                    title="Keluar"
                    onclick={logout}
                >
                    <Icon name="logout" class="h-4 w-4" />
                </button>
            </div>
        </div>
    </div>
</Sidebar>
