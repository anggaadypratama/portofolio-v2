<script lang="ts">
    import { Form } from "@inertiajs/svelte";

    import Button from "@/components/atoms/Button.svelte";
    import Input from "@/components/atoms/Input.svelte";
    import Textarea from "@/components/atoms/Textarea.svelte";
    import FormField from "@/components/molecules/FormField.svelte";
    import { dateInput } from "@/lib/format";
    import type { Experience } from "@/types";

    interface Props {
        experience?: Experience | null;
        onsuccess?: () => void;
        oncancel: () => void;
    }

    let { experience, onsuccess, oncancel }: Props = $props();

    const action = $derived(
        experience ? `/experiences/${experience.id}` : "/experiences",
    );
    const method = $derived(experience ? "put" : "post");
</script>

<div
    class="mx-auto max-w-3xl rounded-2xl border border-gray-200 bg-white p-6 shadow-xs sm:p-8 dark:border-gray-800 dark:bg-gray-900"
>
    <h1
        class="text-xl font-semibold tracking-tight text-gray-900 dark:text-white"
    >
        {experience ? "Edit pengalaman kerja" : "Tambah pengalaman kerja"}
    </h1>
    <p class="mt-1 text-sm text-gray-500 dark:text-gray-400">
        Isi informasi posisi dengan lengkap.
    </p>

    <Form {action} {method} class="mt-6 space-y-5" onSuccess={onsuccess}>
        {#snippet children({ errors, processing })}
            <div class="grid gap-4 sm:grid-cols-2">
                <FormField
                    label="Nama perusahaan"
                    name="company_name"
                    error={errors.company_name}
                    required
                >
                    <Input
                        id="company_name"
                        name="company_name"
                        type="text"
                        value={experience?.company_name ?? ""}
                        required
                        invalid={Boolean(errors.company_name)}
                    />
                </FormField>
                <FormField
                    label="Jabatan"
                    name="role_title"
                    error={errors.role_title}
                    required
                >
                    <Input
                        id="role_title"
                        name="role_title"
                        type="text"
                        value={experience?.role_title ?? ""}
                        required
                        invalid={Boolean(errors.role_title)}
                    />
                </FormField>
            </div>

            <FormField
                label="Jenis kerja"
                name="employment_type"
                error={errors.employment_type}
                required
                hint="Contoh: Penuh waktu, Kontrak, Magang, Freelance."
            >
                <Input
                    id="employment_type"
                    name="employment_type"
                    type="text"
                    value={experience?.employment_type ?? ""}
                    required
                    invalid={Boolean(errors.employment_type)}
                />
            </FormField>

            <div class="grid gap-4 sm:grid-cols-2">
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
                        value={dateInput(experience?.start_date)}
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
                        value={dateInput(experience?.end_date)}
                        invalid={Boolean(errors.end_date)}
                    />
                </FormField>
            </div>

            <FormField
                label="Uraian"
                name="description"
                error={errors.description}
                required
            >
                <Textarea
                    id="description"
                    name="description"
                    rows={6}
                    value={experience?.description ?? ""}
                    required
                    invalid={Boolean(errors.description)}
                ></Textarea>
            </FormField>

            <div
                class="flex flex-wrap items-center gap-2 border-t border-gray-100 pt-5 dark:border-gray-800"
            >
                <Button
                    type="submit"
                    variant="primary"
                    size="md"
                    disabled={processing}
                >
                    {processing
                        ? "Menyimpan…"
                        : experience
                          ? "Simpan perubahan"
                          : "Tambah pengalaman"}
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
