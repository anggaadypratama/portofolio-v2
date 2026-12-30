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
    import DateRange from "@/components/molecules/DateRange.svelte";
    import EmptyState from "@/components/molecules/EmptyState.svelte";
    import Modal from "@/components/molecules/Modal.svelte";
    import ProjectsForm from "@/components/organisms/Form/ProjectsForm.svelte";
    import type { Experience, Project, Tool } from "@/types";

    interface Props {
        projects: Project[];
        tools: Tool[];
        experiences: Experience[];
        project?: Project;
    }

    let { projects, tools, experiences }: Props = $props();

    let isFormOpen = $state(false);
    let editing = $state<Project | null>(null);

    const createModal = () => {
        editing = null;
        isFormOpen = true;
    };

    const closeModal = () => {
        isFormOpen = false;
        editing = null;
    };

    const fetchProject = (id: string, open: boolean) => {
        router.reload({
            data: { project_id: id },
            only: ["project"],
            preserveUrl: true,
            onSuccess: (page) => {
                editing = (page.props.project as Project | undefined) ?? null;
                if (open) isFormOpen = true;
            },
        });
    };

    const editModal = (id: string) => fetchProject(id, true);
    const refreshProject = () => {
        if (editing) fetchProject(editing.id, false);
    };
</script>

<Modal isActive={isFormOpen} closed={(isClosed) => !isClosed && closeModal()}>
    {#snippet children()}
        <ProjectsForm
            project={editing}
            {tools}
            {experiences}
            onsuccess={closeModal}
            onrefresh={refreshProject}
            oncancel={closeModal}
        />
    {/snippet}
</Modal>

<AdminPageHeader
    title="Proyek"
    description="Kelola proyek, tools, tautan, dan galeri gambar."
>
    {#snippet action()}
        <Button onclick={createModal}>
            <Icon name="plus" class="h-4 w-4" />
            Tambah proyek
        </Button>
    {/snippet}
</AdminPageHeader>

{#if projects.length === 0}
    <EmptyState
        title="Belum ada proyek"
        description="Tambahkan proyek pertama untuk mulai membangun studi kasus."
        icon="folder"
    >
        {#snippet action()}
            <Button onclick={createModal}>
                <Icon name="plus" class="h-4 w-4" />
                Tambah proyek
            </Button>
        {/snippet}
    </EmptyState>
{:else}
    <Table
        class="overflow-hidden rounded-2xl border border-gray-200 shadow-xs dark:border-gray-800"
    >
        <TableHead>
            <TableHeadCell>Proyek</TableHeadCell>
            <TableHeadCell>Status</TableHeadCell>
            <TableHeadCell>Periode</TableHeadCell>
            <TableHeadCell><span class="sr-only">Aksi</span></TableHeadCell>
        </TableHead>
        <TableBody>
            {#each projects as project}
                <TableBodyRow>
                    <TableBodyCell>
                        <p class="font-medium text-gray-900 dark:text-white">
                            {project.title}
                        </p>
                        <p
                            class="font-mono text-xs text-gray-500 dark:text-gray-400"
                        >
                            /{project.slug}
                        </p>
                    </TableBodyCell>
                    <TableBodyCell>
                        {#if project.is_featured}
                            <Badge tone="warning">Unggulan</Badge>
                        {:else}
                            <Badge tone="neutral">Reguler</Badge>
                        {/if}
                    </TableBodyCell>
                    <TableBodyCell>
                        <DateRange
                            start={project.start_date}
                            end={project.end_date}
                        />
                    </TableBodyCell>
                    <TableBodyCell>
                        <div
                            class="flex flex-wrap items-center justify-end gap-2"
                        >
                            <a
                                href="/projects/{project.slug}"
                                target="_blank"
                                rel="noreferrer"
                                class="text-sm font-medium text-gray-500 hover:text-primary-700 dark:text-gray-400 dark:hover:text-primary-300"
                            >
                                Lihat
                            </a>
                            <Button
                                class="text-sm font-semibold hover:underline"
                                size="xs"
                                onclick={() => editModal(project.id)}
                            >
                                Edit
                            </Button>
                            <ConfirmDeleteButton
                                href="/projects/{project.slug}"
                                message="Menghapus proyek juga akan menghapus tautan, gambar, dan relasi tools-nya. Lanjutkan?"
                            />
                        </div>
                    </TableBodyCell>
                </TableBodyRow>
            {/each}
        </TableBody>
    </Table>
{/if}
