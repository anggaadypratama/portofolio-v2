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

    import Icon from "@/components/atoms/Icon.svelte";
    import ConfirmDeleteButton from "@/components/molecules/ConfirmDeleteButton.svelte";
    import DateRange from "@/components/molecules/DateRange.svelte";
    import AdminPageHeader from "@/components/molecules/AdminPageHeader.svelte";
    import EmptyState from "@/components/molecules/EmptyState.svelte";
    import type { Experience } from "@/types";
    import Button from "@/components/atoms/Button.svelte";
    import Modal from "@/components/molecules/Modal.svelte";
    import ExperiencesForm from "@/components/organisms/Form/ExperiencesForm.svelte";

    interface Props {
        experiences: Experience[];
        experience?: Experience;
    }

    let { experiences }: Props = $props();

    let isFormOpen = $state(false);
    let editing = $state<Experience | null>(null);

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
            data: { experience_id: id },
            only: ["experience"],
            preserveUrl: true,
            onSuccess: (page) => {
                editing =
                    (page.props.experience as Experience | undefined) ?? null;
                isFormOpen = true;
            },
        });
    };
</script>

<Modal isActive={isFormOpen} closed={(isClosed) => !isClosed && closeModal()}>
    {#snippet children()}
        <ExperiencesForm
            experience={editing}
            onsuccess={closeModal}
            oncancel={closeModal}
        />
    {/snippet}
</Modal>

<AdminPageHeader
    title="Pengalaman Kerja"
    description="Kelola riwayat posisi, perusahaan, periode, dan uraian pengalaman."
>
    {#snippet action()}
        <Button onclick={createModal}>
            <Icon name="plus" class="h-4 w-4" />
            Tambah pengalaman
        </Button>
    {/snippet}
</AdminPageHeader>

{#if experiences.length === 0}
    <EmptyState
        title="Belum ada pengalaman"
        description="Tambahkan pengalaman kerja pertama Anda."
        icon="briefcase"
    >
        {#snippet action()}
            <Button onclick={createModal}>
                <Icon name="plus" class="h-4 w-4" />
                Tambah pengalaman
            </Button>
        {/snippet}
    </EmptyState>
{:else}
    <Table
        class="overflow-hidden rounded-2xl border border-gray-200 shadow-xs dark:border-gray-800"
    >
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
                        <p class="font-medium text-gray-900 dark:text-white">
                            {experience.role_title}
                        </p>
                        <p
                            class="text-sm text-primary-700 dark:text-primary-300"
                        >
                            {experience.company_name}
                        </p>
                    </TableBodyCell>
                    <TableBodyCell>{experience.employment_type}</TableBodyCell>
                    <TableBodyCell>
                        <DateRange
                            start={experience.start_date}
                            end={experience.end_date}
                        />
                    </TableBodyCell>
                    <TableBodyCell>
                        <div
                            class="flex flex-wrap items-center justify-end gap-2"
                        >
                            <Button
                                class="text-sm font-semibold hover:underline "
                                size="xs"
                                onclick={() => editModal(experience.id)}
                            >
                                Edit
                            </Button>
                            <ConfirmDeleteButton
                                href="/experiences/{experience.id}"
                            />
                        </div>
                    </TableBodyCell>
                </TableBodyRow>
            {/each}
        </TableBody>
    </Table>
{/if}
