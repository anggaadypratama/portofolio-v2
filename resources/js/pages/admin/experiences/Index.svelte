<script lang="ts">
    import { Link } from '@inertiajs/svelte';
    import { Table, TableBody, TableBodyCell, TableBodyRow, TableHead, TableHeadCell } from 'flowbite-svelte';

    import ButtonLink from '@/components/atoms/ButtonLink.svelte';
    import Icon from '@/components/atoms/Icon.svelte';
    import ConfirmDeleteButton from '@/components/molecules/ConfirmDeleteButton.svelte';
    import DateRange from '@/components/molecules/DateRange.svelte';
    import AdminPageHeader from '@/components/molecules/AdminPageHeader.svelte';
    import EmptyState from '@/components/molecules/EmptyState.svelte';
    import AdminLayout from '@/components/templates/AdminLayout.svelte';
    import type { Experience } from '@/types';

    interface Props {
        experiences: Experience[];
    }

    let { experiences }: Props = $props();
</script>

<AdminLayout title="Pengalaman" subtitle="Riwayat pengalaman kerja">
    <AdminPageHeader title="Pengalaman Kerja" description="Kelola riwayat posisi, perusahaan, periode, dan uraian pengalaman.">
        {#snippet action()}
            <ButtonLink href="/experiences/create" variant="primary">
                <Icon name="plus" class="h-4 w-4" />
                Tambah pengalaman
            </ButtonLink>
        {/snippet}
    </AdminPageHeader>

    {#if experiences.length === 0}
        <EmptyState title="Belum ada pengalaman" description="Tambahkan pengalaman kerja pertama Anda." icon="briefcase">
            {#snippet action()}
                <ButtonLink href="/experiences/create" variant="primary">Tambah pengalaman</ButtonLink>
            {/snippet}
        </EmptyState>
    {:else}
        <Table class="overflow-hidden rounded-2xl border border-gray-200 shadow-xs dark:border-gray-800">
            <TableHead>
                <TableHeadCell>Posisi & perusahaan</TableHeadCell>
                <TableHeadCell>Jenis kerja</TableHeadCell>
                <TableHeadCell>Periode</TableHeadCell>
                <TableHeadCell><span class="sr-only">Aksi</span></TableHeadCell>
            </TableHead>
            <TableBody>
                {#each experiences as experience}
                    <TableBodyRow>
                        <TableBodyCell>
                            <p class="font-medium text-gray-900 dark:text-white">{experience.role_title}</p>
                            <p class="text-sm text-primary-700 dark:text-primary-300">{experience.company_name}</p>
                        </TableBodyCell>
                        <TableBodyCell>{experience.employment_type}</TableBodyCell>
                        <TableBodyCell><DateRange start={experience.start_date} end={experience.end_date} /></TableBodyCell>
                        <TableBodyCell>
                            <div class="flex flex-wrap items-center justify-end gap-2">
                                <Link href="/experiences/{experience.id}/edit" class="text-sm font-semibold text-primary-700 hover:underline dark:text-primary-300">Edit</Link>
                                <ConfirmDeleteButton href="/experiences/{experience.id}" />
                            </div>
                        </TableBodyCell>
                    </TableBodyRow>
                {/each}
            </TableBody>
        </Table>
    {/if}
</AdminLayout>
