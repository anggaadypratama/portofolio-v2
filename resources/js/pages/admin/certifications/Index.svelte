<script lang="ts">
    import { Link } from '@inertiajs/svelte';
    import { Table, TableBody, TableBodyCell, TableBodyRow, TableHead, TableHeadCell } from 'flowbite-svelte';

    import ButtonLink from '@/components/atoms/ButtonLink.svelte';
    import Icon from '@/components/atoms/Icon.svelte';
    import AdminPageHeader from '@/components/molecules/AdminPageHeader.svelte';
    import ConfirmDeleteButton from '@/components/molecules/ConfirmDeleteButton.svelte';
    import EmptyState from '@/components/molecules/EmptyState.svelte';
    import AdminLayout from '@/components/templates/AdminLayout.svelte';
    import { formatMonthYear } from '@/lib/format';
    import type { Certification } from '@/types';

    interface Props {
        certifications: Certification[];
    }

    let { certifications }: Props = $props();
</script>

<AdminLayout title="Sertifikasi" subtitle="Kredensial dan tautan verifikasi">
    <AdminPageHeader title="Sertifikasi" description="Kelola sertifikasi, penerbit, tanggal, ID kredensial, dan tautan verifikasi.">
        {#snippet action()}
            <ButtonLink href="/certifications/create" variant="primary">
                <Icon name="plus" class="h-4 w-4" />
                Tambah sertifikasi
            </ButtonLink>
        {/snippet}
    </AdminPageHeader>

    {#if certifications.length === 0}
        <EmptyState title="Belum ada sertifikasi" description="Tambahkan sertifikasi pertama Anda." icon="badge-check" />
    {:else}
        <Table class="overflow-hidden rounded-2xl border border-gray-200 shadow-xs dark:border-gray-800">
            <TableHead>
                <TableHeadCell>Nama</TableHeadCell>
                <TableHeadCell>Penerbit</TableHeadCell>
                <TableHeadCell>Terbit</TableHeadCell>
                <TableHeadCell>Kredensial</TableHeadCell>
                <TableHeadCell><span class="sr-only">Aksi</span></TableHeadCell>
            </TableHead>
            <TableBody>
                {#each certifications as certification}
                    <TableBodyRow>
                        <TableBodyCell><span class="font-medium text-gray-900 dark:text-white">{certification.name}</span></TableBodyCell>
                        <TableBodyCell>{certification.issuing_organization}</TableBodyCell>
                        <TableBodyCell>{formatMonthYear(certification.issue_date)}</TableBodyCell>
                        <TableBodyCell>
                            {#if certification.credential_url}
                                <a href={certification.credential_url} target="_blank" rel="noreferrer" class="text-sm font-medium text-primary-700 hover:underline dark:text-primary-300">Verifikasi ↗</a>
                            {:else}
                                <span class="text-gray-400">—</span>
                            {/if}
                        </TableBodyCell>
                        <TableBodyCell>
                            <div class="flex flex-wrap items-center justify-end gap-2">
                                <Link href="/certifications/{certification.id}/edit" class="text-sm font-semibold text-primary-700 hover:underline dark:text-primary-300">Edit</Link>
                                <ConfirmDeleteButton href="/certifications/{certification.id}" />
                            </div>
                        </TableBodyCell>
                    </TableBodyRow>
                {/each}
            </TableBody>
        </Table>
    {/if}
</AdminLayout>
