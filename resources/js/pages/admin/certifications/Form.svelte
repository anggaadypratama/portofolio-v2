<script lang="ts">
    import { Form } from '@inertiajs/svelte';

    import Button from '@/components/atoms/Button.svelte';
    import ButtonLink from '@/components/atoms/ButtonLink.svelte';
    import Icon from '@/components/atoms/Icon.svelte';
    import Input from '@/components/atoms/Input.svelte';
    import FormField from '@/components/molecules/FormField.svelte';
    import AdminLayout from '@/components/templates/AdminLayout.svelte';
    import { dateInput } from '@/lib/format';
    import type { Certification } from '@/types';

    interface Props {
        certification: Certification | null;
    }

    let { certification }: Props = $props();

    const action = $derived(certification ? `/certifications/${certification.id}` : '/certifications');
    const method = $derived(certification ? 'put' : 'post');
</script>

<AdminLayout title={certification ? 'Edit sertifikasi' : 'Tambah sertifikasi'} subtitle="Kredensial profesional">
    <div class="mx-auto max-w-3xl">
        <a href="/certifications" class="inline-flex items-center gap-1.5 text-sm font-medium text-gray-500 hover:text-primary-700 dark:text-gray-400 dark:hover:text-primary-300">
            <Icon name="arrow-left" class="h-4 w-4" />
            Kembali ke daftar
        </a>
        <div class="mt-4 rounded-2xl border border-gray-200 bg-white p-6 shadow-xs sm:p-8 dark:border-gray-800 dark:bg-gray-900">
            <h1 class="text-xl font-semibold tracking-tight text-gray-900 dark:text-white">{certification ? 'Edit sertifikasi' : 'Tambah sertifikasi'}</h1>
            <Form {action} {method} class="mt-6 space-y-5">
                {#snippet children({ errors, processing })}
                    <div class="grid gap-4 sm:grid-cols-2">
                        <FormField label="Nama sertifikasi" name="name" error={errors.name} required>
                            <Input id="name" name="name" type="text" value={certification?.name ?? ''} required invalid={Boolean(errors.name)} />
                        </FormField>
                        <FormField label="Organisasi penerbit" name="issuing_organization" error={errors.issuing_organization} required>
                            <Input id="issuing_organization" name="issuing_organization" type="text" value={certification?.issuing_organization ?? ''} required invalid={Boolean(errors.issuing_organization)} />
                        </FormField>
                    </div>
                    <div class="grid gap-4 sm:grid-cols-2">
                        <FormField label="Tanggal terbit" name="issue_date" error={errors.issue_date} required>
                            <Input id="issue_date" name="issue_date" type="date" value={dateInput(certification?.issue_date)} required invalid={Boolean(errors.issue_date)} />
                        </FormField>
                        <FormField label="Tanggal kedaluwarsa" name="expiration_date" error={errors.expiration_date} hint="Kosongkan jika berlaku selamanya.">
                            <Input id="expiration_date" name="expiration_date" type="date" value={dateInput(certification?.expiration_date)} invalid={Boolean(errors.expiration_date)} />
                        </FormField>
                    </div>
                    <FormField label="ID kredensial" name="credential_id" error={errors.credential_id} hint="Opsional">
                        <Input id="credential_id" name="credential_id" type="text" value={certification?.credential_id ?? ''} invalid={Boolean(errors.credential_id)} />
                    </FormField>
                    <div class="grid gap-4 sm:grid-cols-2">
                        <FormField label="URL verifikasi" name="credential_url" error={errors.credential_url} hint="Opsional">
                            <Input id="credential_url" name="credential_url" type="url" value={certification?.credential_url ?? ''} placeholder="https://…" invalid={Boolean(errors.credential_url)} />
                        </FormField>
                        <FormField label="URL lencana" name="badge_url" error={errors.badge_url} hint="Opsional — gambar lencana.">
                            <Input id="badge_url" name="badge_url" type="url" value={certification?.badge_url ?? ''} placeholder="https://…" invalid={Boolean(errors.badge_url)} />
                        </FormField>
                    </div>
                    <div class="flex flex-wrap gap-2 border-t border-gray-100 pt-5 dark:border-gray-800">
                        <Button type="submit" variant="primary" size="md" disabled={processing}>{processing ? 'Menyimpan…' : 'Simpan sertifikasi'}</Button>
                        <ButtonLink href="/certifications" variant="secondary" size="md">Batal</ButtonLink>
                    </div>
                {/snippet}
            </Form>
        </div>
    </div>
</AdminLayout>
