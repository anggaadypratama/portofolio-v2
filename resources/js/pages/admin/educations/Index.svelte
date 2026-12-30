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
    import DateRange from "@/components/molecules/DateRange.svelte";
    import EmptyState from "@/components/molecules/EmptyState.svelte";
    import Modal from "@/components/molecules/Modal.svelte";
    import EducationsForm from "@/components/organisms/Form/EducationsForm.svelte";
    import type { Education } from "@/types";

    interface Props {
        educations: Education[];
        education?: Education;
    }

    let { educations }: Props = $props();

    let isFormOpen = $state(false);
    let editing = $state<Education | null>(null);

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
            data: { education_id: id },
            only: ["education"],
            preserveUrl: true,
            onSuccess: (page) => {
                editing =
                    (page.props.education as Education | undefined) ?? null;
                isFormOpen = true;
            },
        });
    };
</script>

<Modal isActive={isFormOpen} closed={(isClosed) => !isClosed && closeModal()}>
    {#snippet children()}
        <EducationsForm
            education={editing}
            onsuccess={closeModal}
            oncancel={closeModal}
        />
    {/snippet}
</Modal>

<AdminPageHeader
    title="Pendidikan"
    description="Kelola institusi, gelar, bidang studi, periode, IPK, dan deskripsi."
>
    {#snippet action()}
        <Button onclick={createModal}>
            <Icon name="plus" class="h-4 w-4" />
            Tambah pendidikan
        </Button>
    {/snippet}
</AdminPageHeader>

{#if educations.length === 0}
    <EmptyState
        title="Belum ada pendidikan"
        description="Tambahkan riwayat pendidikan pertama."
        icon="graduation"
    >
        {#snippet action()}
            <Button onclick={createModal}>
                <Icon name="plus" class="h-4 w-4" />
                Tambah pendidikan
            </Button>
        {/snippet}
    </EmptyState>
{:else}
    <Table
        class="overflow-hidden rounded-2xl border border-gray-200 shadow-xs dark:border-gray-800"
    >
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
                        <p class="font-medium text-gray-900 dark:text-white">
                            {education.institution_name}
                        </p>
                        {#if education.gpa}<p
                                class="text-xs text-gray-500 dark:text-gray-400"
                            >
                                IPK {education.gpa}
                            </p>{/if}
                    </TableBodyCell>
                    <TableBodyCell>
                        <p class="text-sm text-gray-700 dark:text-gray-300">
                            {education.degree}
                        </p>
                        <p class="text-xs text-gray-500 dark:text-gray-400">
                            {education.field_of_study}
                        </p>
                    </TableBodyCell>
                    <TableBodyCell>
                        <DateRange
                            start={education.start_date}
                            end={education.end_date}
                        />
                    </TableBodyCell>
                    <TableBodyCell>
                        <div
                            class="flex flex-wrap items-center justify-end gap-2"
                        >
                            <Button
                                class="text-sm font-semibold hover:underline"
                                size="xs"
                                onclick={() => editModal(education.id)}
                            >
                                Edit
                            </Button>
                            <ConfirmDeleteButton
                                href="/educations/{education.id}"
                            />
                        </div>
                    </TableBodyCell>
                </TableBodyRow>
            {/each}
        </TableBody>
    </Table>
{/if}
