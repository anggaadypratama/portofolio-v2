<script lang="ts">
    import { Link, usePage } from '@inertiajs/svelte';
    import { Table, TableBody, TableBodyCell, TableBodyRow, TableHead, TableHeadCell } from 'flowbite-svelte';

    import Badge from '@/components/atoms/Badge.svelte';
    import Icon from '@/components/atoms/Icon.svelte';
    import StatCard from '@/components/molecules/StatCard.svelte';
    import StatusBadge from '@/components/molecules/StatusBadge.svelte';
    import AdminLayout from '@/components/templates/AdminLayout.svelte';
    import { formatDateTime } from '@/lib/format';
    import type { DashboardStats, Inquiry, SharedProps } from '@/types';

    interface Props {
        stats: DashboardStats;
        recent_inquiries: Inquiry[];
    }

    let { stats, recent_inquiries }: Props = $props();

    const page = usePage();
    const shared = $derived(page.props as unknown as SharedProps);
    const firstName = $derived((shared.auth?.user?.name ?? 'Administrator').split(/\s+/)[0]);

    const statusRows = $derived([
        { key: 'unread', label: 'Belum dibaca', count: stats.inquiries.unread, tone: 'warning' as const },
        { key: 'read', label: 'Sudah dibaca', count: stats.inquiries.read, tone: 'info' as const },
        { key: 'replied', label: 'Sudah dibalas', count: stats.inquiries.replied, tone: 'success' as const },
        { key: 'archived', label: 'Diarsipkan', count: stats.inquiries.archived, tone: 'neutral' as const },
    ]);

    const modules = $derived([
        { label: 'Pengalaman', count: stats.experiences, href: '/experiences', icon: 'briefcase' },
        { label: 'Proyek', count: stats.projects, href: '/projects', icon: 'folder' },
        { label: 'Kategori keterampilan', count: stats.skill_categories, href: '/skills/categories', icon: 'layers' },
        { label: 'Tools', count: stats.tools, href: '/skills/tools', icon: 'code' },
        { label: 'Pendidikan', count: stats.educations, href: '/educations', icon: 'graduation' },
        { label: 'Sertifikasi', count: stats.certifications, href: '/certifications', icon: 'badge-check' },
        { label: 'Kontak', count: stats.contacts, href: '/contacts', icon: 'globe' },
    ]);
</script>

<AdminLayout title="Dashboard" subtitle="Ringkasan konten dan pesan masuk">
    <div class="mb-6 flex flex-col gap-4 rounded-2xl border border-gray-200 bg-white p-6 shadow-xs sm:flex-row sm:items-center sm:justify-between dark:border-gray-800 dark:bg-gray-900">
        <div>
            <p class="text-sm font-medium text-primary-600 dark:text-primary-400">Selamat datang, {firstName} 👋</p>
            <h1 class="mt-1 text-2xl font-semibold tracking-tight text-gray-900 dark:text-white">Ringkasan portofolio</h1>
            <p class="mt-1 text-sm text-gray-500 dark:text-gray-400">Kelola konten portofolio dan tindak lanjuti pesan masuk dari satu tempat.</p>
        </div>
        <div class="flex flex-wrap gap-2">
            <Link
                href="/projects/create"
                class="inline-flex items-center gap-1.5 rounded-lg bg-primary-600 px-3.5 py-2 text-sm font-medium text-white transition hover:bg-primary-700"
            >
                <Icon name="plus" class="h-4 w-4" />
                Proyek baru
            </Link>
            <Link
                href="/inquiries"
                class="inline-flex items-center gap-1.5 rounded-lg border border-gray-200 px-3.5 py-2 text-sm font-medium text-gray-700 transition hover:bg-gray-50 dark:border-gray-700 dark:text-gray-200 dark:hover:bg-gray-800"
            >
                <Icon name="inbox" class="h-4 w-4" />
                Kotak masuk
                {#if stats.inquiries.unread > 0}
                    <span class="rounded-full bg-amber-100 px-1.5 text-xs font-semibold text-amber-800 dark:bg-amber-900 dark:text-amber-200">{stats.inquiries.unread}</span>
                {/if}
            </Link>
        </div>
    </div>

    <div class="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
        <StatCard label="Pengalaman kerja" value={stats.experiences} description="Tercatat di CMS" icon="briefcase" />
        <StatCard label="Proyek" value={stats.projects} description="{stats.featured_projects} ditandai unggulan" icon="folder" />
        <StatCard label="Tools" value={stats.tools} description="{stats.skill_categories} kategori keterampilan" icon="code" />
        <StatCard label="Pesan belum dibaca" value={stats.inquiries.unread} description="Perlu ditindaklanjuti" icon="inbox" />
    </div>

    <div class="mt-6 grid gap-6 lg:grid-cols-[1.25fr_0.75fr]">
        <div class="rounded-2xl border border-gray-200 bg-white p-6 shadow-xs dark:border-gray-800 dark:bg-gray-900">
            <div class="mb-4 flex items-center justify-between">
                <div>
                    <h2 class="text-base font-semibold text-gray-900 dark:text-white">Status pesan masuk</h2>
                    <p class="text-sm text-gray-500 dark:text-gray-400">Ringkasan tindak lanjut pesan masuk.</p>
                </div>
                <Icon name="bell" class="h-5 w-5 text-gray-400" />
            </div>
            <div class="grid gap-3 sm:grid-cols-2">
                {#each statusRows as row}
                    <div class="flex items-center justify-between rounded-xl border border-gray-100 bg-gray-50/70 px-4 py-3 dark:border-gray-800 dark:bg-gray-800/40">
                        <div class="flex items-center gap-2.5">
                            <Badge tone={row.tone}>{row.label}</Badge>
                        </div>
                        <span class="text-xl font-semibold text-gray-900 dark:text-white">{row.count}</span>
                    </div>
                {/each}
            </div>
        </div>

        <div class="rounded-2xl border border-gray-200 bg-white p-6 shadow-xs dark:border-gray-800 dark:bg-gray-900">
            <h2 class="text-base font-semibold text-gray-900 dark:text-white">Konten situs</h2>
            <p class="text-sm text-gray-500 dark:text-gray-400">Pintasan pengelolaan modul.</p>
            <div class="mt-4 grid gap-2 sm:grid-cols-2">
                {#each modules as module}
                    <Link
                        href={module.href}
                        class="group flex items-center gap-2.5 rounded-xl border border-gray-100 px-3 py-2.5 transition hover:border-primary-200 hover:bg-primary-50/40 dark:border-gray-800 dark:hover:border-primary-900 dark:hover:bg-primary-950/30"
                    >
                        <span class="flex h-8 w-8 items-center justify-center rounded-lg bg-gray-100 text-gray-600 transition group-hover:bg-primary-100 group-hover:text-primary-700 dark:bg-gray-800 dark:text-gray-300">
                            <Icon name={module.icon} class="h-4 w-4" />
                        </span>
                        <span class="min-w-0 flex-1">
                            <span class="block truncate text-xs font-medium text-gray-700 dark:text-gray-300">{module.label}</span>
                            <span class="block text-sm font-semibold text-gray-900 dark:text-white">{module.count}</span>
                        </span>
                    </Link>
                {/each}
            </div>
        </div>
    </div>

    <div class="mt-6">
        <div class="mb-3 flex items-center justify-between">
            <div>
                <h2 class="text-base font-semibold text-gray-900 dark:text-white">Pesan terbaru</h2>
                <p class="text-sm text-gray-500 dark:text-gray-400">Lima inquiry terakhir yang masuk.</p>
            </div>
            <Link href="/inquiries" class="text-sm font-semibold text-primary-700 hover:underline dark:text-primary-300">Lihat semua →</Link>
        </div>
        <Table class="overflow-hidden rounded-2xl border border-gray-200 shadow-xs dark:border-gray-800">
            <TableHead>
                <TableHeadCell>Pengirim</TableHeadCell>
                <TableHeadCell>Subjek</TableHeadCell>
                <TableHeadCell>Status</TableHeadCell>
                <TableHeadCell>Waktu</TableHeadCell>
                <TableHeadCell><span class="sr-only">Aksi</span></TableHeadCell>
            </TableHead>
            <TableBody>
                {#if recent_inquiries.length === 0}
                    <TableBodyRow>
                        <TableBodyCell colspan={5}>
                            <p class="py-6 text-center text-sm text-gray-500 dark:text-gray-400">Belum ada pesan masuk.</p>
                        </TableBodyCell>
                    </TableBodyRow>
                {:else}
                    {#each recent_inquiries as inquiry}
                        <TableBodyRow>
                            <TableBodyCell>
                                <p class="font-medium text-gray-900 dark:text-white">{inquiry.sender_name}</p>
                                <p class="text-xs text-gray-500 dark:text-gray-400">{inquiry.sender_email}</p>
                            </TableBodyCell>
                            <TableBodyCell>
                                <span class="line-clamp-1 text-sm text-gray-700 dark:text-gray-300">{inquiry.subject || '(tanpa subjek)'}</span>
                            </TableBodyCell>
                            <TableBodyCell><StatusBadge status={inquiry.status} /></TableBodyCell>
                            <TableBodyCell><span class="whitespace-nowrap text-xs text-gray-500 dark:text-gray-400">{formatDateTime(inquiry.created_at)}</span></TableBodyCell>
                            <TableBodyCell>
                                <Link href="/inquiries/{inquiry.id}" class="text-sm font-semibold text-primary-700 hover:underline dark:text-primary-300">Buka</Link>
                            </TableBodyCell>
                        </TableBodyRow>
                    {/each}
                {/if}
            </TableBody>
        </Table>
    </div>
</AdminLayout>
