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
    import AdminPageHeader from "@/components/molecules/AdminPageHeader.svelte";
    import EmptyState from "@/components/molecules/EmptyState.svelte";
    import Modal from "@/components/molecules/Modal.svelte";
    import CategoriesForm from "@/components/organisms/Form/CategoriesForm.svelte";
    import type { SkillCategory } from "@/types";

    interface Props {
        categories: SkillCategory[];
        category?: SkillCategory;
    }

    let { categories }: Props = $props();

    let isFormOpen = $state(false);
    let editing = $state<SkillCategory | null>(null);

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
            data: { category_id: id },
            only: ["category"],
            preserveUrl: true,
            onSuccess: (page) => {
                editing =
                    (page.props.category as SkillCategory | undefined) ?? null;
                isFormOpen = true;
            },
        });
    };
</script>

<Modal isActive={isFormOpen} closed={(isClosed) => !isClosed && closeModal()}>
    {#snippet children()}
        <CategoriesForm
            category={editing}
            onsuccess={closeModal}
            oncancel={closeModal}
        />
    {/snippet}
</Modal>

<AdminPageHeader
    title="Kategori Keterampilan"
    description="Kelompokkan tools per kategori dan atur urutan tampilnya."
>
    {#snippet action()}
        <Button onclick={createModal}>
            <Icon name="plus" class="h-4 w-4" />
            Tambah kategori
        </Button>
    {/snippet}
</AdminPageHeader>

{#if categories.length === 0}
    <EmptyState
        title="Belum ada kategori"
        description="Buat kategori pertama untuk mulai menambahkan tools."
        icon="layers"
    >
        {#snippet action()}
            <Button onclick={createModal}>
                <Icon name="plus" class="h-4 w-4" />
                Tambah kategori
            </Button>
        {/snippet}
    </EmptyState>
{:else}
    <Table
        class="overflow-hidden rounded-2xl border border-gray-200 shadow-xs dark:border-gray-800"
    >
        <TableHead>
            <TableHeadCell>Nama kategori</TableHeadCell>
            <TableHeadCell>Urutan tampil</TableHeadCell>
            <TableHeadCell><span class="sr-only">Aksi</span></TableHeadCell>
        </TableHead>
        <TableBody>
            {#each categories as category}
                <TableBodyRow>
                    <TableBodyCell>
                        <span class="font-medium text-gray-900 dark:text-white">
                            {category.name}
                        </span>
                    </TableBodyCell>
                    <TableBodyCell>{category.display_order}</TableBodyCell>
                    <TableBodyCell>
                        <div
                            class="flex flex-wrap items-center justify-end gap-2"
                        >
                            <Button
                                class="text-sm font-semibold hover:underline"
                                size="xs"
                                onclick={() => editModal(category.id)}
                            >
                                Edit
                            </Button>
                            <ConfirmDeleteButton
                                href="/skills/categories/{category.id}"
                                message="Menghapus kategori juga akan menghapus tools di dalamnya. Lanjutkan?"
                            />
                        </div>
                    </TableBodyCell>
                </TableBodyRow>
            {/each}
        </TableBody>
    </Table>
{/if}
