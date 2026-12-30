<script lang="ts">
    import { Form } from "@inertiajs/svelte";

    import Button from "@/components/atoms/Button.svelte";
    import Input from "@/components/atoms/Input.svelte";
    import Select from "@/components/atoms/Select.svelte";
    import FormField from "@/components/molecules/FormField.svelte";
    import LogoBadge from "@/components/molecules/LogoBadge.svelte";
    import { fieldClass } from "@/lib/styles";
    import type { Contact } from "@/types";

    interface Props {
        contact: Contact | null;
        onsuccess?: () => void;
        oncancel: () => void;
    }

    let { contact, onsuccess, oncancel }: Props = $props();

    const action = $derived(contact ? `/contacts/${contact.id}` : "/contacts");
    const method = $derived(contact ? "put" : "post");

    let preview = $state("");

    function onFileChange(event: Event) {
        const file = (event.currentTarget as HTMLInputElement).files?.[0];
        preview = file ? URL.createObjectURL(file) : "";
    }
</script>

<div
    class="mx-auto max-w-2xl rounded-2xl border border-gray-200 bg-white p-6 shadow-xs sm:p-8 dark:border-gray-800 dark:bg-gray-900"
>
    <h1
        class="text-xl font-semibold tracking-tight text-gray-900 dark:text-white"
    >
        {contact ? "Edit kontak" : "Tambah kontak"}
    </h1>
    <p class="mt-1 text-sm text-gray-500 dark:text-gray-400">
        Ikon disimpan di penyimpanan objek RustFS dan dibersihkan otomatis saat
        diganti atau dihapus.
    </p>

    <Form
        {action}
        {method}
        class="mt-6 space-y-5"
        enctype="multipart/form-data"
        onSuccess={onsuccess}
    >
        {#snippet children({ errors, processing })}
            <div
                class="flex items-center gap-3 rounded-xl border border-gray-100 bg-gray-50/70 p-3 dark:border-gray-800 dark:bg-gray-800/40"
            >
                <LogoBadge
                    src={preview || contact?.icon_url}
                    name={contact?.platform || "Kontak"}
                    class="h-11 w-11"
                />
                <div>
                    <p
                        class="text-sm font-medium text-gray-900 dark:text-white"
                    >
                        Ikon kontak
                    </p>
                    <p class="text-xs text-gray-500 dark:text-gray-400">
                        Gambar JPG, PNG, WebP, atau GIF — maksimal 2 MB.
                    </p>
                </div>
            </div>

            <div class="grid gap-4 sm:grid-cols-2">
                <FormField
                    label="Platform"
                    name="platform"
                    error={errors.platform}
                    required
                >
                    <Input
                        id="platform"
                        name="platform"
                        type="text"
                        value={contact?.platform ?? ""}
                        placeholder="GitHub / LinkedIn / Email"
                        required
                        invalid={Boolean(errors.platform)}
                    />
                </FormField>
                <FormField
                    label="Username / nama akun"
                    name="username"
                    error={errors.username}
                    required
                >
                    <Input
                        id="username"
                        name="username"
                        type="text"
                        value={contact?.username ?? ""}
                        placeholder="anggaadypratama"
                        required
                        invalid={Boolean(errors.username)}
                    />
                </FormField>
            </div>

            <FormField
                label="URL profil"
                name="url"
                error={errors.url}
                required
            >
                <Input
                    id="url"
                    name="url"
                    type="url"
                    value={contact?.url ?? ""}
                    placeholder="https://github.com/anggaadypratama"
                    required
                    invalid={Boolean(errors.url)}
                />
            </FormField>

            <FormField
                label="Ikon"
                name="icon"
                error={errors.icon}
                required={!contact}
                hint={contact
                    ? "Biarkan kosong jika tidak mengganti ikon."
                    : "Wajib saat membuat kontak baru."}
            >
                <input
                    id="icon"
                    name="icon"
                    type="file"
                    accept="image/png,image/jpeg,image/webp,image/gif"
                    required={!contact}
                    onchange={onFileChange}
                    class="{fieldClass} file:mr-3 file:rounded-md file:border-0 file:bg-gray-100 file:px-3 file:py-1.5 file:text-sm file:font-medium file:text-gray-700 dark:file:bg-gray-800 dark:file:text-gray-200"
                />
            </FormField>

            <div class="grid gap-4 sm:grid-cols-2">
                <FormField
                    label="Status"
                    name="is_active"
                    error={errors.is_active}
                >
                    <Select
                        id="is_active"
                        name="is_active"
                        invalid={Boolean(errors.is_active)}
                    >
                        <option
                            value="true"
                            selected={(contact?.is_active ?? true) === true}
                        >
                            Aktif — tampil di portofolio
                        </option>
                        <option
                            value="false"
                            selected={(contact?.is_active ?? true) === false}
                        >
                            Nonaktif — disembunyikan
                        </option>
                    </Select>
                </FormField>
                <FormField
                    label="Urutan tampil"
                    name="display_order"
                    error={errors.display_order}
                    hint="Angka lebih kecil tampil lebih dahulu."
                >
                    <Input
                        id="display_order"
                        name="display_order"
                        type="number"
                        min="0"
                        value={String(contact?.display_order ?? 0)}
                        invalid={Boolean(errors.display_order)}
                    />
                </FormField>
            </div>

            <div
                class="flex flex-wrap gap-2 border-t border-gray-100 pt-5 dark:border-gray-800"
            >
                <Button
                    type="submit"
                    variant="primary"
                    size="md"
                    disabled={processing}
                >
                    {processing
                        ? "Menyimpan…"
                        : contact
                          ? "Simpan perubahan"
                          : "Tambah kontak"}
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
