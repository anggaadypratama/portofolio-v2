<script lang="ts">
    import { Form } from "@inertiajs/svelte";

    import Button from "@/components/atoms/Button.svelte";
    import Input from "@/components/atoms/Input.svelte";
    import Textarea from "@/components/atoms/Textarea.svelte";
    import FormField from "@/components/molecules/FormField.svelte";
    import { dateInput } from "@/lib/format";
    import type { Education } from "@/types";

    interface Props {
        education: Education | null;
        onsuccess?: () => void;
        oncancel: () => void;
    }

    let { education, onsuccess, oncancel }: Props = $props();

    const action = $derived(
        education ? `/educations/${education.id}` : "/educations",
    );
    const method = $derived(education ? "put" : "post");
</script>

<div
    class="mx-auto max-w-3xl rounded-2xl border border-gray-200 bg-white p-6 shadow-xs sm:p-8 dark:border-gray-800 dark:bg-gray-900"
>
    <h1
        class="text-xl font-semibold tracking-tight text-gray-900 dark:text-white"
    >
        {education ? "Edit pendidikan" : "Tambah pendidikan"}
    </h1>
    <Form {action} {method} class="mt-6 space-y-5" onSuccess={onsuccess}>
        {#snippet children({ errors, processing })}
            <FormField
                label="Institusi"
                name="institution_name"
                error={errors.institution_name}
                required
            >
                <Input
                    id="institution_name"
                    name="institution_name"
                    type="text"
                    value={education?.institution_name ?? ""}
                    required
                    invalid={Boolean(errors.institution_name)}
                />
            </FormField>
            <div class="grid gap-4 sm:grid-cols-2">
                <FormField
                    label="Gelar"
                    name="degree"
                    error={errors.degree}
                    required
                >
                    <Input
                        id="degree"
                        name="degree"
                        type="text"
                        value={education?.degree ?? ""}
                        placeholder="Sarjana / D4 / Magister"
                        required
                        invalid={Boolean(errors.degree)}
                    />
                </FormField>
                <FormField
                    label="Bidang studi"
                    name="field_of_study"
                    error={errors.field_of_study}
                    required
                >
                    <Input
                        id="field_of_study"
                        name="field_of_study"
                        type="text"
                        value={education?.field_of_study ?? ""}
                        required
                        invalid={Boolean(errors.field_of_study)}
                    />
                </FormField>
            </div>
            <div class="grid gap-4 sm:grid-cols-[1fr_1fr_0.6fr]">
                <FormField
                    label="Tanggal mulai"
                    name="start_date"
                    error={errors.start_date}
                    required
                >
                    <Input
                        id="start_date"
                        name="start_date"
                        type="date"
                        value={dateInput(education?.start_date)}
                        required
                        invalid={Boolean(errors.start_date)}
                    />
                </FormField>
                <FormField
                    label="Tanggal selesai"
                    name="end_date"
                    error={errors.end_date}
                    hint="Kosongkan jika masih berjalan."
                >
                    <Input
                        id="end_date"
                        name="end_date"
                        type="date"
                        value={dateInput(education?.end_date)}
                        invalid={Boolean(errors.end_date)}
                    />
                </FormField>
                <FormField
                    label="IPK"
                    name="gpa"
                    error={errors.gpa}
                    hint="Opsional"
                >
                    <Input
                        id="gpa"
                        name="gpa"
                        type="text"
                        value={education?.gpa ?? ""}
                        placeholder="3.9/4.0"
                        invalid={Boolean(errors.gpa)}
                    />
                </FormField>
            </div>
            <FormField
                label="Deskripsi"
                name="description"
                error={errors.description}
                hint="Opsional — tesis, fokus studi, atau pencapaian."
            >
                <Textarea
                    id="description"
                    name="description"
                    rows={5}
                    value={education?.description ?? ""}
                    invalid={Boolean(errors.description)}
                ></Textarea>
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
                    {processing ? "Menyimpan…" : "Simpan pendidikan"}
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
