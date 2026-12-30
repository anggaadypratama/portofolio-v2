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
    import ConfirmDeleteButton from "@/components/molecules/ConfirmDeleteButton.svelte";
    import LogoBadge from "@/components/molecules/LogoBadge.svelte";
    import AdminPageHeader from "@/components/molecules/AdminPageHeader.svelte";
    import EmptyState from "@/components/molecules/EmptyState.svelte";
    import Modal from "@/components/molecules/Modal.svelte";
    import ToolsForm from "@/components/organisms/Form/ToolsForm.svelte";
    import type { SkillCategory, Tool } from "@/types";

    interface Props {
        tools: Tool[];
        categories: SkillCategory[];
        tool?: Tool;
    }

    let { tools, categories }: Props = $props();

    let isFormOpen = $state(false);
    let editing = $state<Tool | null>(null);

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
            data: { tool_id: id },
            only: ["tool"],
            preserveUrl: true,
            onSuccess: (page) => {
                editing = (page.props.tool as Tool | undefined) ?? null;
                isFormOpen = true;
            },
        });
    };
</script>

<Modal isActive={isFormOpen} closed={(isClosed) => !isClosed && closeModal()}>
    {#snippet children()}
        <ToolsForm
            tool={editing}
            {categories}
            onsuccess={closeModal}
            oncancel={closeModal}
        />
    {/snippet}
</Modal>

<AdminPageHeader
    title="Tools"
    description="Kelola daftar tool berikon yang tampil di bawah kategori keterampilan."
>
    {#snippet action()}
        <Button onclick={createModal}>
            <Icon name="plus" class="h-4 w-4" />
            Tambah tool
        </Button>
    {/snippet}
</AdminPageHeader>

{#if tools.length === 0}
    <EmptyState
        title="Belum ada tools"
        description="Tambahkan tool dan kaitkan dengan kategori keterampilan."
        icon="code"
    >
        {#snippet action()}
            <Button onclick={createModal}>
                <Icon name="plus" class="h-4 w-4" />
                Tambah tool
            </Button>
        {/snippet}
    </EmptyState>
{:else}
    <Table
        class="overflow-hidden rounded-2xl border border-gray-200 shadow-xs dark:border-gray-800"
    >
        <TableHead>
            <TableHeadCell>Tool</TableHeadCell>
            <TableHeadCell>Kategori</TableHeadCell>
            <TableHeadCell><span class="sr-only">Aksi</span></TableHeadCell>
        </TableHead>
        <TableBody>
            {#each tools as tool}
                <TableBodyRow>
                    <TableBodyCell>
                        <div class="flex items-center gap-3">
                            <LogoBadge
                                src={tool.icon_url}
                                name={tool.name}
                                class="h-9 w-9"
                            />
                            <span
                                class="font-medium text-gray-900 dark:text-white"
                            >
                                {tool.name}
                            </span>
                        </div>
                    </TableBodyCell>
                    <TableBodyCell>{tool.category?.name ?? "—"}</TableBodyCell>
                    <TableBodyCell>
                        <div
                            class="flex flex-wrap items-center justify-end gap-2"
                        >
                            <Button
                                class="text-sm font-semibold hover:underline"
                                size="xs"
                                onclick={() => editModal(tool.id)}
                            >
                                Edit
                            </Button>
                            <ConfirmDeleteButton
                                href="/skills/tools/{tool.id}"
                            />
                        </div>
                    </TableBodyCell>
                </TableBodyRow>
            {/each}
        </TableBody>
    </Table>
{/if}
