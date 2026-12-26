<script lang="ts">
    import { Link } from '@inertiajs/svelte';
    import { Table, TableBody, TableBodyCell, TableBodyRow, TableHead, TableHeadCell } from 'flowbite-svelte';

    import Badge from '@/components/atoms/Badge.svelte';
    import ButtonLink from '@/components/atoms/ButtonLink.svelte';
    import Icon from '@/components/atoms/Icon.svelte';
    import AdminPageHeader from '@/components/molecules/AdminPageHeader.svelte';
    import ConfirmDeleteButton from '@/components/molecules/ConfirmDeleteButton.svelte';
    import DateRange from '@/components/molecules/DateRange.svelte';
    import EmptyState from '@/components/molecules/EmptyState.svelte';
    import AdminLayout from '@/components/templates/AdminLayout.svelte';
    import type { Project } from '@/types';

    interface Props {
        projects: Project[];
    }

    let { projects }: Props = $props();
</script>

<AdminLayout title="Proyek" subtitle="Studi kasus dan bukti karya">
    <AdminPageHeader title="Proyek" description="Kelola proyek, tools, tautan, dan galeri gambar.">
        {#snippet action()}
            <ButtonLink href="/projects/create" variant="primary">
                <Icon name="plus" class="h-4 w-4" />
                Tambah proyek
            </ButtonLink>
        {/snippet}
    </AdminPageHeader>

    {#if projects.length === 0}
        <EmptyState title="Belum ada proyek" description="Tambahkan proyek pertama untuk mulai membangun studi kasus." icon="folder">
            {#snippet action()}
                <ButtonLink href="/projects/create" variant="primary">Tambah proyek</ButtonLink>
            {/snippet}
        </EmptyState>
    {:else}
        <Table class="overflow-hidden rounded-2xl border border-gray-200 shadow-xs dark:border-gray-800">
            <TableHead>
                <TableHeadCell>Proyek</TableHeadCell>
                <TableHeadCell>Status</TableHeadCell>
                <TableHeadCell>Periode</TableHeadCell>
                <TableHeadCell><span class="sr-only">Aksi</span></TableHeadCell>
            </TableHead>
            <TableBody>
                {#each projects as project}
                    <TableBodyRow>
                        <TableBodyCell>
                            <p class="font-medium text-gray-900 dark:text-white">{project.title}</p>
                            <p class="font-mono text-xs text-gray-500 dark:text-gray-400">/{project.slug}</p>
                        </TableBodyCell>
                        <TableBodyCell>
                            {#if project.is_featured}
                                <Badge tone="warning">Unggulan</Badge>
                            {:else}
                                <Badge tone="neutral">Reguler</Badge>
                            {/if}
                        </TableBodyCell>
                        <TableBodyCell><DateRange start={project.start_date} end={project.end_date} /></TableBodyCell>
                        <TableBodyCell>
                            <div class="flex flex-wrap items-center justify-end gap-2">
                                <a href="/projects/{project.slug}" target="_blank" rel="noreferrer" class="text-sm font-medium text-gray-500 hover:text-primary-700 dark:text-gray-400 dark:hover:text-primary-300">Lihat</a>
                                <Link href="/projects/{project.slug}/edit" class="text-sm font-semibold text-primary-700 hover:underline dark:text-primary-300">Edit</Link>
                                <ConfirmDeleteButton href="/projects/{project.slug}" message="Menghapus proyek juga akan menghapus tautan, gambar, dan relasi tools-nya. Lanjutkan?" />
                            </div>
                        </TableBodyCell>
                    </TableBodyRow>
                {/each}
            </TableBody>
        </Table>
    {/if}
</AdminLayout>
