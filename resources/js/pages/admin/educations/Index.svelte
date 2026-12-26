<script lang="ts">
    import { Link } from '@inertiajs/svelte';
    import { Table, TableBody, TableBodyCell, TableBodyRow, TableHead, TableHeadCell } from 'flowbite-svelte';

    import ButtonLink from '@/components/atoms/ButtonLink.svelte';
    import Icon from '@/components/atoms/Icon.svelte';
    import AdminPageHeader from '@/components/molecules/AdminPageHeader.svelte';
    import ConfirmDeleteButton from '@/components/molecules/ConfirmDeleteButton.svelte';
    import DateRange from '@/components/molecules/DateRange.svelte';
    import EmptyState from '@/components/molecules/EmptyState.svelte';
    import AdminLayout from '@/components/templates/AdminLayout.svelte';
    import type { Education } from '@/types';

    interface Props {
        educations: Education[];
    }

    let { educations }: Props = $props();
</script>

<AdminLayout title="Pendidikan" subtitle="Riwayat pendidikan">
    <AdminPageHeader title="Pendidikan" description="Kelola institusi, gelar, bidang studi, periode, IPK, dan deskripsi.">
        {#snippet action()}
            <ButtonLink href="/educations/create" variant="primary">
                <Icon name="plus" class="h-4 w-4" />
                Tambah pendidikan
            </ButtonLink>
        {/snippet}
    </AdminPageHeader>

    {#if educations.length === 0}
        <EmptyState title="Belum ada pendidikan" description="Tambahkan riwayat pendidikan pertama." icon="graduation" />
    {:else}
        <Table class="overflow-hidden rounded-2xl border border-gray-200 shadow-xs dark:border-gray-800">
            <TableHead>
                <TableHeadCell>Institusi</TableHeadCell>
                <TableHeadCell>Gelar & bidang</TableHeadCell>
                <TableHeadCell>Periode</TableHeadCell>
                <TableHeadCell><span class="sr-only">Aksi</span></TableHeadCell>
            </TableHead>
            <TableBody>
                {#each educations as education}
                    <TableBodyRow>
                        <TableBodyCell>
                            <p class="font-medium text-gray-900 dark:text-white">{education.institution_name}</p>
                            {#if education.gpa}<p class="text-xs text-gray-500 dark:text-gray-400">IPK {education.gpa}</p>{/if}
                        </TableBodyCell>
                        <TableBodyCell>
                            <p class="text-sm text-gray-700 dark:text-gray-300">{education.degree}</p>
                            <p class="text-xs text-gray-500 dark:text-gray-400">{education.field_of_study}</p>
                        </TableBodyCell>
                        <TableBodyCell><DateRange start={education.start_date} end={education.end_date} /></TableBodyCell>
                        <TableBodyCell>
                            <div class="flex flex-wrap items-center justify-end gap-2">
                                <Link href="/educations/{education.id}/edit" class="text-sm font-semibold text-primary-700 hover:underline dark:text-primary-300">Edit</Link>
                                <ConfirmDeleteButton href="/educations/{education.id}" />
                            </div>
                        </TableBodyCell>
                    </TableBodyRow>
                {/each}
            </TableBody>
        </Table>
    {/if}
</AdminLayout>
