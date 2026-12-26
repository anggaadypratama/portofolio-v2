<script lang="ts">
    import { Link } from '@inertiajs/svelte';
    import { Table, TableBody, TableBodyCell, TableBodyRow, TableHead, TableHeadCell } from 'flowbite-svelte';

    import Badge from '@/components/atoms/Badge.svelte';
    import ButtonLink from '@/components/atoms/ButtonLink.svelte';
    import Icon from '@/components/atoms/Icon.svelte';
    import AdminPageHeader from '@/components/molecules/AdminPageHeader.svelte';
    import ConfirmDeleteButton from '@/components/molecules/ConfirmDeleteButton.svelte';
    import EmptyState from '@/components/molecules/EmptyState.svelte';
    import LogoBadge from '@/components/molecules/LogoBadge.svelte';
    import AdminLayout from '@/components/templates/AdminLayout.svelte';
    import type { Contact } from '@/types';

    interface Props {
        contacts: Contact[];
    }

    let { contacts }: Props = $props();
</script>

<AdminLayout title="Kontak" subtitle="Kanal kontak portofolio">
    <AdminPageHeader title="Kontak" description="Kelola kanal kontak, ikon, status aktif, dan urutan tampil.">
        {#snippet action()}
            <ButtonLink href="/contacts/create" variant="primary">
                <Icon name="plus" class="h-4 w-4" />
                Tambah kontak
            </ButtonLink>
        {/snippet}
    </AdminPageHeader>

    {#if contacts.length === 0}
        <EmptyState title="Belum ada kontak" description="Tambahkan kanal kontak seperti GitHub, LinkedIn, atau email." icon="globe">
            {#snippet action()}
                <ButtonLink href="/contacts/create" variant="primary">Tambah kontak</ButtonLink>
            {/snippet}
        </EmptyState>
    {:else}
        <Table class="overflow-hidden rounded-2xl border border-gray-200 shadow-xs dark:border-gray-800">
            <TableHead>
                <TableHeadCell>Kanal</TableHeadCell>
                <TableHeadCell>URL</TableHeadCell>
                <TableHeadCell>Status</TableHeadCell>
                <TableHeadCell>Urutan</TableHeadCell>
                <TableHeadCell><span class="sr-only">Aksi</span></TableHeadCell>
            </TableHead>
            <TableBody>
                {#each contacts as contact}
                    <TableBodyRow>
                        <TableBodyCell>
                            <div class="flex items-center gap-3">
                                <LogoBadge src={contact.icon_url} name={contact.platform} class="h-9 w-9" />
                                <div>
                                    <p class="font-medium text-gray-900 dark:text-white">{contact.platform}</p>
                                    {#if contact.username}<p class="text-xs text-gray-500 dark:text-gray-400">{contact.username}</p>{/if}
                                </div>
                            </div>
                        </TableBodyCell>
                        <TableBodyCell>
                            <a href={contact.url} target="_blank" rel="noreferrer" class="block max-w-[220px] truncate text-sm text-primary-700 hover:underline dark:text-primary-300">{contact.url}</a>
                        </TableBodyCell>
                        <TableBodyCell>
                            {#if contact.is_active}
                                <Badge tone="success">Aktif</Badge>
                            {:else}
                                <Badge tone="neutral">Nonaktif</Badge>
                            {/if}
                        </TableBodyCell>
                        <TableBodyCell>{contact.display_order}</TableBodyCell>
                        <TableBodyCell>
                            <div class="flex flex-wrap items-center justify-end gap-2">
                                <Link href="/contacts/{contact.id}/edit" class="text-sm font-semibold text-primary-700 hover:underline dark:text-primary-300">Edit</Link>
                                <ConfirmDeleteButton href="/contacts/{contact.id}" />
                            </div>
                        </TableBodyCell>
                    </TableBodyRow>
                {/each}
            </TableBody>
        </Table>
    {/if}
</AdminLayout>
