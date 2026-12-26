<script lang="ts">
    import { Link } from '@inertiajs/svelte';
    import { Table, TableBody, TableBodyCell, TableBodyRow, TableHead, TableHeadCell } from 'flowbite-svelte';

    import Badge from '@/components/atoms/Badge.svelte';
    import EmptyState from '@/components/molecules/EmptyState.svelte';
    import StatusBadge from '@/components/molecules/StatusBadge.svelte';
    import AdminLayout from '@/components/templates/AdminLayout.svelte';
    import { formatDateTime } from '@/lib/format';
    import type { Inquiry } from '@/types';

    interface Props {
        inquiries: Inquiry[];
        filter: string;
    }

    let { inquiries, filter }: Props = $props();

    const tabs = [
        { value: '', label: 'Semua' },
        { value: 'unread', label: 'Belum dibaca' },
        { value: 'read', label: 'Sudah dibaca' },
        { value: 'replied', label: 'Sudah dibalas' },
        { value: 'archived', label: 'Diarsipkan' },
    ];
</script>

<AdminLayout title="Kotak masuk" subtitle="Pesan masuk">
    <div class="mb-6">
        <h1 class="text-2xl font-semibold tracking-tight text-gray-900 dark:text-white">Kotak Masuk</h1>
        <p class="mt-1 text-sm text-gray-500 dark:text-gray-400">Baca, tandai, dan tindak lanjuti pesan masuk.</p>
    </div>

    <div class="mb-4 flex flex-wrap gap-2">
        {#each tabs as tab}
            <Link
                href={tab.value ? `/inquiries?status=${tab.value}` : '/inquiries'}
                class="rounded-full border px-3.5 py-1.5 text-sm font-medium transition {filter === tab.value
                    ? 'border-primary-600 bg-primary-600 text-white'
                    : 'border-gray-200 bg-white text-gray-600 hover:bg-gray-50 dark:border-gray-700 dark:bg-gray-900 dark:text-gray-300 dark:hover:bg-gray-800'}"
            >
                {tab.label}
            </Link>
        {/each}
    </div>

    {#if inquiries.length === 0}
        <EmptyState
            title="Tidak ada pesan"
            description={filter ? 'Tidak ada pesan dengan status ini.' : 'Belum ada pesan masuk.'}
            icon="inbox"
        />
    {:else}
        <Table class="overflow-hidden rounded-2xl border border-gray-200 shadow-xs dark:border-gray-800">
            <TableHead>
                <TableHeadCell>Pengirim</TableHeadCell>
                <TableHeadCell>Subjek</TableHeadCell>
                <TableHeadCell>Status</TableHeadCell>
                <TableHeadCell>Masuk</TableHeadCell>
                <TableHeadCell><span class="sr-only">Aksi</span></TableHeadCell>
            </TableHead>
            <TableBody>
                {#each inquiries as inquiry}
                    <TableBodyRow>
                        <TableBodyCell>
                            <p class="font-medium text-gray-900 dark:text-white">{inquiry.sender_name}</p>
                            <p class="text-xs text-gray-500 dark:text-gray-400">{inquiry.sender_email}</p>
                        </TableBodyCell>
                        <TableBodyCell>
                            <p class="line-clamp-1 text-sm text-gray-700 dark:text-gray-300">{inquiry.subject || '(tanpa subjek)'}</p>
                            <p class="line-clamp-1 text-xs text-gray-500 dark:text-gray-400">{inquiry.message}</p>
                        </TableBodyCell>
                        <TableBodyCell>
                            <div class="flex items-center gap-2">
                                <StatusBadge status={inquiry.status} />
                                {#if inquiry.status === 'unread'}<Badge tone="warning">Baru</Badge>{/if}
                            </div>
                        </TableBodyCell>
                        <TableBodyCell><span class="whitespace-nowrap text-xs text-gray-500 dark:text-gray-400">{formatDateTime(inquiry.created_at)}</span></TableBodyCell>
                        <TableBodyCell>
                            <Link href="/inquiries/{inquiry.id}" class="inline-flex items-center gap-1.5 text-sm font-semibold text-primary-700 hover:underline dark:text-primary-300">
                                Detail
                                <span aria-hidden="true">→</span>
                            </Link>
                        </TableBodyCell>
                    </TableBodyRow>
                {/each}
            </TableBody>
        </Table>
    {/if}
</AdminLayout>
