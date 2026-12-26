<script lang="ts">
    import { Link } from '@inertiajs/svelte';
    import { Table, TableBody, TableBodyCell, TableBodyRow, TableHead, TableHeadCell } from 'flowbite-svelte';

    import ButtonLink from '@/components/atoms/ButtonLink.svelte';
    import Icon from '@/components/atoms/Icon.svelte';
    import ConfirmDeleteButton from '@/components/molecules/ConfirmDeleteButton.svelte';
    import LogoBadge from '@/components/molecules/LogoBadge.svelte';
    import AdminPageHeader from '@/components/molecules/AdminPageHeader.svelte';
    import EmptyState from '@/components/molecules/EmptyState.svelte';
    import AdminLayout from '@/components/templates/AdminLayout.svelte';
    import type { Tool } from '@/types';

    interface Props {
        tools: Tool[];
    }

    let { tools }: Props = $props();
</script>

<AdminLayout title="Tools" subtitle="Perkakas & teknologi di katalog keterampilan">
    <AdminPageHeader title="Tools" description="Kelola daftar tool berikon yang tampil di bawah kategori keterampilan.">
        {#snippet action()}
            <ButtonLink href="/skills/tools/create" variant="primary">
                <Icon name="plus" class="h-4 w-4" />
                Tambah tool
            </ButtonLink>
        {/snippet}
    </AdminPageHeader>

    {#if tools.length === 0}
        <EmptyState title="Belum ada tools" description="Tambahkan tool dan kaitkan dengan kategori keterampilan." icon="code">
            {#snippet action()}
                <ButtonLink href="/skills/tools/create" variant="primary">Tambah tool</ButtonLink>
            {/snippet}
        </EmptyState>
    {:else}
        <Table class="overflow-hidden rounded-2xl border border-gray-200 shadow-xs dark:border-gray-800">
            <TableHead>
                <TableHeadCell>Tool</TableHeadCell>
                <TableHeadCell>Kategori</TableHeadCell>
                <TableHeadCell><span class="sr-only">Aksi</span></TableHeadCell>
            </TableHead>
            <TableBody>
                {#each tools as tool}
                    <TableBodyRow>
                        <TableBodyCell>
                            <div class="flex items-center gap-3">
                                <LogoBadge src={tool.icon_url} name={tool.name} class="h-9 w-9" />
                                <span class="font-medium text-gray-900 dark:text-white">{tool.name}</span>
                            </div>
                        </TableBodyCell>
                        <TableBodyCell>{tool.category?.name ?? '—'}</TableBodyCell>
                        <TableBodyCell>
                            <div class="flex flex-wrap items-center justify-end gap-2">
                                <Link href="/skills/tools/{tool.id}/edit" class="text-sm font-semibold text-primary-700 hover:underline dark:text-primary-300">Edit</Link>
                                <ConfirmDeleteButton href="/skills/tools/{tool.id}" />
                            </div>
                        </TableBodyCell>
                    </TableBodyRow>
                {/each}
            </TableBody>
        </Table>
    {/if}
</AdminLayout>
