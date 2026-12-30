<script lang="ts">
    import { router } from "@inertiajs/svelte";
    import {
        Table,
        TableBody,
        TableBodyCell,
        TableBodyRow,
        TableHead,
        TableHeadCell,
    } from "flowbite-svelte";

    import Badge from "@/components/atoms/Badge.svelte";
    import Button from "@/components/atoms/Button.svelte";
    import Icon from "@/components/atoms/Icon.svelte";
    import AdminPageHeader from "@/components/molecules/AdminPageHeader.svelte";
    import ConfirmDeleteButton from "@/components/molecules/ConfirmDeleteButton.svelte";
    import EmptyState from "@/components/molecules/EmptyState.svelte";
    import LogoBadge from "@/components/molecules/LogoBadge.svelte";
    import Modal from "@/components/molecules/Modal.svelte";
    import ContactsForm from "@/components/organisms/Form/ContactsForm.svelte";
    import type { Contact } from "@/types";

    interface Props {
        contacts: Contact[];
        contact?: Contact;
    }

    let { contacts }: Props = $props();

    let isFormOpen = $state(false);
    let editing = $state<Contact | null>(null);

    const createModal = () => {
        editing = null;
        isFormOpen = true;
    };

    const closeModal = () => {
        isFormOpen = false;
        editing = null;
    };

    const editModal = (id: string) => {
        router.reload({
            data: { contact_id: id },
            only: ["contact"],
            preserveUrl: true,
            onSuccess: (page) => {
                editing = (page.props.contact as Contact | undefined) ?? null;
                isFormOpen = true;
            },
        });
    };
</script>

<Modal isActive={isFormOpen} closed={(isClosed) => !isClosed && closeModal()}>
    {#snippet children()}
        <ContactsForm
            contact={editing}
            onsuccess={closeModal}
            oncancel={closeModal}
        />
    {/snippet}
</Modal>

<AdminPageHeader
    title="Kontak"
    description="Kelola kanal kontak, ikon, status aktif, dan urutan tampil."
>
    {#snippet action()}
        <Button onclick={createModal}>
            <Icon name="plus" class="h-4 w-4" />
            Tambah kontak
        </Button>
    {/snippet}
</AdminPageHeader>

{#if contacts.length === 0}
    <EmptyState
        title="Belum ada kontak"
        description="Tambahkan kanal kontak seperti GitHub, LinkedIn, atau email."
        icon="globe"
    >
        {#snippet action()}
            <Button onclick={createModal}>
                <Icon name="plus" class="h-4 w-4" />
                Tambah kontak
            </Button>
        {/snippet}
    </EmptyState>
{:else}
    <Table
        class="overflow-hidden rounded-2xl border border-gray-200 shadow-xs dark:border-gray-800"
    >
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
                            <LogoBadge
                                src={contact.icon_url}
                                name={contact.platform}
                                class="h-9 w-9"
                            />
                            <div>
                                <p
                                    class="font-medium text-gray-900 dark:text-white"
                                >
                                    {contact.platform}
                                </p>
                                {#if contact.username}<p
                                        class="text-xs text-gray-500 dark:text-gray-400"
                                    >
                                        {contact.username}
                                    </p>{/if}
                            </div>
                        </div>
                    </TableBodyCell>
                    <TableBodyCell>
                        <a
                            href={contact.url}
                            target="_blank"
                            rel="noreferrer"
                            class="block max-w-[220px] truncate text-sm text-primary-700 hover:underline dark:text-primary-300"
                        >
                            {contact.url}
                        </a>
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
                        <div
                            class="flex flex-wrap items-center justify-end gap-2"
                        >
                            <Button
                                class="text-sm font-semibold hover:underline"
                                size="xs"
                                onclick={() => editModal(contact.id)}
                            >
                                Edit
                            </Button>
                            <ConfirmDeleteButton
                                href="/contacts/{contact.id}"
                            />
                        </div>
                    </TableBodyCell>
                </TableBodyRow>
            {/each}
        </TableBody>
    </Table>
{/if}
