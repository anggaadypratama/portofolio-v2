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

    import Button from "@/components/atoms/Button.svelte";
    import Icon from "@/components/atoms/Icon.svelte";
    import AdminPageHeader from "@/components/molecules/AdminPageHeader.svelte";
    import ConfirmDeleteButton from "@/components/molecules/ConfirmDeleteButton.svelte";
    import EmptyState from "@/components/molecules/EmptyState.svelte";
    import Modal from "@/components/molecules/Modal.svelte";
    import CertificationsForm from "@/components/organisms/Form/CertificationsForm.svelte";
    import { formatMonthYear } from "@/lib/format";
    import type { Certification } from "@/types";

    interface Props {
        certifications: Certification[];
        certification?: Certification;
    }

    let { certifications }: Props = $props();

    let isFormOpen = $state(false);
    let editing = $state<Certification | null>(null);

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
            data: { certification_id: id },
            only: ["certification"],
            preserveUrl: true,
            onSuccess: (page) => {
                editing =
                    (page.props.certification as Certification | undefined) ??
                    null;
                isFormOpen = true;
            },
        });
    };
</script>

<Modal isActive={isFormOpen} closed={(isClosed) => !isClosed && closeModal()}>
    {#snippet children()}
        <CertificationsForm
            certification={editing}
            onsuccess={closeModal}
            oncancel={closeModal}
        />
    {/snippet}
</Modal>

<AdminPageHeader
    title="Sertifikasi"
    description="Kelola sertifikasi, penerbit, tanggal, ID kredensial, dan tautan verifikasi."
>
    {#snippet action()}
        <Button onclick={createModal}>
            <Icon name="plus" class="h-4 w-4" />
            Tambah sertifikasi
        </Button>
    {/snippet}
</AdminPageHeader>

{#if certifications.length === 0}
    <EmptyState
        title="Belum ada sertifikasi"
        description="Tambahkan sertifikasi pertama Anda."
        icon="badge-check"
    >
        {#snippet action()}
            <Button onclick={createModal}>
                <Icon name="plus" class="h-4 w-4" />
                Tambah sertifikasi
            </Button>
        {/snippet}
    </EmptyState>
{:else}
    <Table
        class="overflow-hidden rounded-2xl border border-gray-200 shadow-xs dark:border-gray-800"
    >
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
                    <TableBodyCell>
                        <span class="font-medium text-gray-900 dark:text-white">
                            {certification.name}
                        </span>
                    </TableBodyCell>
                    <TableBodyCell>
                        {certification.issuing_organization}
                    </TableBodyCell>
                    <TableBodyCell>
                        {formatMonthYear(certification.issue_date)}
                    </TableBodyCell>
                    <TableBodyCell>
                        {#if certification.credential_url}
                            <a
                                href={certification.credential_url}
                                target="_blank"
                                rel="noreferrer"
                                class="text-sm font-medium text-primary-700 hover:underline dark:text-primary-300"
                            >
                                Verifikasi ↗
                            </a>
                        {:else}
                            <span class="text-gray-400">—</span>
                        {/if}
                    </TableBodyCell>
                    <TableBodyCell>
                        <div
                            class="flex flex-wrap items-center justify-end gap-2"
                        >
                            <Button
                                class="text-sm font-semibold hover:underline"
                                size="xs"
                                onclick={() => editModal(certification.id)}
                            >
                                Edit
                            </Button>
                            <ConfirmDeleteButton
                                href="/certifications/{certification.id}"
                            />
                        </div>
                    </TableBodyCell>
                </TableBodyRow>
            {/each}
        </TableBody>
    </Table>
{/if}
