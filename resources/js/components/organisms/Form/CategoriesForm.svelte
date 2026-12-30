<script lang="ts">
    import { Form } from "@inertiajs/svelte";

    import Button from "@/components/atoms/Button.svelte";
    import Input from "@/components/atoms/Input.svelte";
    import FormField from "@/components/molecules/FormField.svelte";
    import type { SkillCategory } from "@/types";

    interface Props {
        category: SkillCategory | null;
        onsuccess?: () => void;
        oncancel: () => void;
    }

    let { category, onsuccess, oncancel }: Props = $props();

    const action = $derived(
        category ? `/skills/categories/${category.id}` : "/skills/categories",
    );
    const method = $derived(category ? "put" : "post");
</script>

<div
    class="mx-auto max-w-2xl rounded-2xl border border-gray-200 bg-white p-6 shadow-xs sm:p-8 dark:border-gray-800 dark:bg-gray-900"
>
    <h1
        class="text-xl font-semibold tracking-tight text-gray-900 dark:text-white"
    >
        {category
            ? "Edit kategori keterampilan"
            : "Tambah kategori keterampilan"}
    </h1>
    <Form {action} {method} class="mt-6 space-y-5" onSuccess={onsuccess}>
        {#snippet children({ errors, processing })}
            <FormField
                label="Nama kategori"
                name="name"
                error={errors.name}
                required
            >
                <Input
                    id="name"
                    name="name"
                    type="text"
                    value={category?.name ?? ""}
                    required
                    invalid={Boolean(errors.name)}
                />
            </FormField>
            <FormField
                label="Urutan tampil"
                name="display_order"
                error={errors.display_order}
                hint="Angka lebih kecil tampil lebih dahulu. Minimal 0."
            >
                <Input
                    id="display_order"
                    name="display_order"
                    type="number"
                    min="0"
                    value={String(category?.display_order ?? 0)}
                    invalid={Boolean(errors.display_order)}
                />
            </FormField>
            <div
                class="flex flex-wrap gap-2 border-t border-gray-100 pt-5 dark:border-gray-800"
            >
                <Button
                    type="submit"
                    variant="primary"
                    size="md"
                    disabled={processing}
                >
                    {processing ? "Menyimpan…" : "Simpan kategori"}
                </Button>
                <Button
                    type="button"
                    variant="secondary"
                    size="md"
                    onclick={oncancel}
                >
                    Batal
                </Button>
            </div>
        {/snippet}
    </Form>
</div>
