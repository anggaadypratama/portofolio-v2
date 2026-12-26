<script lang="ts">
    import { Link } from '@inertiajs/svelte';
    import { Table, TableBody, TableBodyCell, TableBodyRow, TableHead, TableHeadCell } from 'flowbite-svelte';

    import ButtonLink from '@/components/atoms/ButtonLink.svelte';
    import Icon from '@/components/atoms/Icon.svelte';
    import ConfirmDeleteButton from '@/components/molecules/ConfirmDeleteButton.svelte';
    import AdminPageHeader from '@/components/molecules/AdminPageHeader.svelte';
    import EmptyState from '@/components/molecules/EmptyState.svelte';
    import AdminLayout from '@/components/templates/AdminLayout.svelte';
    import type { SkillCategory } from '@/types';

    interface Props {
        categories: SkillCategory[];
    }

    let { categories }: Props = $props();
</script>

<AdminLayout title="Kategori keterampilan" subtitle="Pengelompokan tools portofolio">
    <AdminPageHeader title="Kategori Keterampilan" description="Kelompokkan tools per kategori dan atur urutan tampilnya.">
        {#snippet action()}
            <ButtonLink href="/skills/categories/create" variant="primary">
                <Icon name="plus" class="h-4 w-4" />
                Tambah kategori
            </ButtonLink>
        {/snippet}
    </AdminPageHeader>

    {#if categories.length === 0}
        <EmptyState title="Belum ada kategori" description="Buat kategori pertama untuk mulai menambahkan tools." icon="layers">
            {#snippet action()}
                <ButtonLink href="/skills/categories/create" variant="primary">Tambah kategori</ButtonLink>
            {/snippet}
        </EmptyState>
    {:else}
        <Table class="overflow-hidden rounded-2xl border border-gray-200 shadow-xs dark:border-gray-800">
            <TableHead>
                <TableHeadCell>Nama kategori</TableHeadCell>
                <TableHeadCell>Urutan tampil</TableHeadCell>
                <TableHeadCell><span class="sr-only">Aksi</span></TableHeadCell>
            </TableHead>
            <TableBody>
                {#each categories as category}
                    <TableBodyRow>
                        <TableBodyCell><span class="font-medium text-gray-900 dark:text-white">{category.name}</span></TableBodyCell>
                        <TableBodyCell>{category.display_order}</TableBodyCell>
                        <TableBodyCell>
                            <div class="flex flex-wrap items-center justify-end gap-2">
                                <Link href="/skills/categories/{category.id}/edit" class="text-sm font-semibold text-primary-700 hover:underline dark:text-primary-300">Edit</Link>
                                <ConfirmDeleteButton href="/skills/categories/{category.id}" message="Menghapus kategori juga akan menghapus tools di dalamnya. Lanjutkan?" />
                            </div>
                        </TableBodyCell>
                    </TableBodyRow>
                {/each}
            </TableBody>
        </Table>
    {/if}
</AdminLayout>
