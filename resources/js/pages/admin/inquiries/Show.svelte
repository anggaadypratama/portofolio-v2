<script lang="ts">
    import { Form } from '@inertiajs/svelte';

    import Button from '@/components/atoms/Button.svelte';
    import ButtonLink from '@/components/atoms/ButtonLink.svelte';
    import Icon from '@/components/atoms/Icon.svelte';
    import Select from '@/components/atoms/Select.svelte';
    import ConfirmDeleteButton from '@/components/molecules/ConfirmDeleteButton.svelte';
    import FormField from '@/components/molecules/FormField.svelte';
    import StatusBadge from '@/components/molecules/StatusBadge.svelte';
    import AdminLayout from '@/components/templates/AdminLayout.svelte';
    import { formatDateTime } from '@/lib/format';
    import type { Inquiry } from '@/types';

    interface Props {
        inquiry: Inquiry;
    }

    let { inquiry }: Props = $props();

    const statuses = [
        { value: 'unread', label: 'Belum dibaca' },
        { value: 'read', label: 'Sudah dibaca' },
        { value: 'replied', label: 'Sudah dibalas' },
        { value: 'archived', label: 'Diarsipkan' },
    ];
</script>

<AdminLayout title="Detail pesan" subtitle="Tindak lanjut pesan masuk">
    <div class="mx-auto max-w-3xl">
        <a href="/inquiries" class="inline-flex items-center gap-1.5 text-sm font-medium text-gray-500 hover:text-primary-700 dark:text-gray-400 dark:hover:text-primary-300">
            <Icon name="arrow-left" class="h-4 w-4" />
            Kembali ke kotak masuk
        </a>

        <div class="mt-4 rounded-2xl border border-gray-200 bg-white p-6 shadow-xs sm:p-8 dark:border-gray-800 dark:bg-gray-900">
            <div class="flex flex-wrap items-start justify-between gap-3">
                <div>
                    <div class="flex flex-wrap items-center gap-2">
                        <StatusBadge status={inquiry.status} />
                        <span class="text-xs text-gray-500 dark:text-gray-400">Masuk {formatDateTime(inquiry.created_at)}</span>
                    </div>
                    <h1 class="mt-3 text-xl font-semibold tracking-tight text-gray-900 dark:text-white">
                        {inquiry.subject || '(Tanpa subjek)'}
                    </h1>
                    <p class="mt-1 text-sm text-gray-600 dark:text-gray-300">
                        Dari <span class="font-medium text-gray-900 dark:text-white">{inquiry.sender_name}</span> ·
                        <a href="mailto:{inquiry.sender_email}" class="text-primary-700 hover:underline dark:text-primary-300">{inquiry.sender_email}</a>
                    </p>
                </div>
                <ConfirmDeleteButton href="/inquiries/{inquiry.id}" label="Hapus pesan" message="Hapus pesan ini? Pesan akan di-soft-delete dan tidak tampil di kotak masuk." size="sm" />
            </div>

            <div class="mt-6 rounded-xl border border-gray-100 bg-gray-50/70 p-5 dark:border-gray-800 dark:bg-gray-800/40">
                <p class="text-sm leading-relaxed whitespace-pre-line text-gray-700 dark:text-gray-200">{inquiry.message}</p>
            </div>

            <div class="mt-6 border-t border-gray-100 pt-6 dark:border-gray-800">
                <h2 class="text-sm font-semibold text-gray-900 dark:text-white">Perbarui status</h2>
                <p class="mt-1 text-xs text-gray-500 dark:text-gray-400">
                    Status awal <span class="font-medium">unread</span>. Ubah ke <span class="font-medium">replied</span> setelah membalas di luar aplikasi, lalu <span class="font-medium">archived</span> bila selesai.
                </p>

                <Form action="/inquiries/{inquiry.id}" method="put" class="mt-4 flex flex-col gap-3 sm:flex-row sm:items-end">
                    {#snippet children({ errors, processing })}
                        <div class="w-full sm:max-w-xs">
                            <FormField label="Status pesan" name="status" error={errors.status}>
                                <Select id="status" name="status" invalid={Boolean(errors.status)}>
                                    {#each statuses as status}
                                        <option value={status.value} selected={inquiry.status === status.value}>{status.label}</option>
                                    {/each}
                                </Select>
                            </FormField>
                        </div>
                        <Button type="submit" variant="primary" size="sm" disabled={processing}>{processing ? 'Menyimpan…' : 'Simpan status'}</Button>
                    {/snippet}
                </Form>
            </div>
        </div>

        <div class="mt-4 flex items-center justify-between">
            <ButtonLink href="/inquiries" variant="secondary" size="sm">
                <Icon name="arrow-left" class="h-4 w-4" />
                Daftar pesan
            </ButtonLink>
            <a href="mailto:{inquiry.sender_email}?subject=Re: {inquiry.subject ?? 'Pesan Anda'}" class="inline-flex items-center gap-1.5 rounded-lg bg-gray-900 px-3.5 py-2 text-sm font-medium text-white transition hover:bg-gray-700 dark:bg-white dark:text-gray-900 dark:hover:bg-gray-200">
                <Icon name="mail" class="h-4 w-4" />
                Balas via email
            </a>
        </div>
    </div>
</AdminLayout>
