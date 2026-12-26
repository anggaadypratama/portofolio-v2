<script lang="ts">
    import { Form } from '@inertiajs/svelte';
    import { untrack } from 'svelte';

    import Button from '@/components/atoms/Button.svelte';
    import ButtonLink from '@/components/atoms/ButtonLink.svelte';
    import Icon from '@/components/atoms/Icon.svelte';
    import Input from '@/components/atoms/Input.svelte';
    import Select from '@/components/atoms/Select.svelte';
    import FormField from '@/components/molecules/FormField.svelte';
    import LogoBadge from '@/components/molecules/LogoBadge.svelte';
    import AdminLayout from '@/components/templates/AdminLayout.svelte';
    import type { SkillCategory, Tool } from '@/types';

    interface Props {
        tool: Tool | null;
        categories: SkillCategory[];
    }

    let { tool, categories }: Props = $props();

    const action = $derived(tool ? `/skills/tools/${tool.id}` : '/skills/tools');
    const method = $derived(tool ? 'put' : 'post');
    let iconUrl = $state(untrack(() => tool?.icon_url ?? ''));
</script>

<AdminLayout title={tool ? 'Edit tool' : 'Tambah tool'} subtitle="Katalog keterampilan">
    <div class="mx-auto max-w-2xl">
        <a href="/skills/tools" class="inline-flex items-center gap-1.5 text-sm font-medium text-gray-500 hover:text-primary-700 dark:text-gray-400 dark:hover:text-primary-300">
            <Icon name="arrow-left" class="h-4 w-4" />
            Kembali ke daftar
        </a>

        <div class="mt-4 rounded-2xl border border-gray-200 bg-white p-6 shadow-xs sm:p-8 dark:border-gray-800 dark:bg-gray-900">
            <h1 class="text-xl font-semibold tracking-tight text-gray-900 dark:text-white">{tool ? 'Edit tool' : 'Tambah tool'}</h1>

            <Form {action} {method} class="mt-6 space-y-5">
                {#snippet children({ errors, processing })}
                    <div class="flex items-center gap-3 rounded-xl border border-gray-100 bg-gray-50/70 p-3 dark:border-gray-800 dark:bg-gray-800/40">
                        <LogoBadge src={iconUrl} name={tool?.name || 'Tool'} class="h-11 w-11" />
                        <div>
                            <p class="text-sm font-medium text-gray-900 dark:text-white">Pratinjau ikon</p>
                            <p class="text-xs text-gray-500 dark:text-gray-400">Ikon tampil di samping nama tool pada portofolio.</p>
                        </div>
                    </div>

                    <FormField label="Nama tool" name="name" error={errors.name} required>
                        <Input id="name" name="name" type="text" value={tool?.name ?? ''} required invalid={Boolean(errors.name)} />
                    </FormField>

                    <FormField label="Kategori" name="category_id" error={errors.category_id} required>
                        <Select id="category_id" name="category_id" required invalid={Boolean(errors.category_id)}>
                            <option value="">Pilih kategori…</option>
                            {#each categories as category}
                                <option value={category.id} selected={tool?.category_id === category.id}>{category.name}</option>
                            {/each}
                        </Select>
                    </FormField>

                    <FormField label="URL ikon" name="icon_url" error={errors.icon_url} required hint="URL publik gambar ikon (PNG/SVG/WebP).">
                        <Input
                            id="icon_url"
                            name="icon_url"
                            type="url"
                            value={iconUrl}
                            oninput={(event) => (iconUrl = (event.currentTarget as HTMLInputElement).value)}
                            placeholder="https://…"
                            required
                            invalid={Boolean(errors.icon_url)}
                        />
                    </FormField>

                    <div class="flex flex-wrap gap-2 border-t border-gray-100 pt-5 dark:border-gray-800">
                        <Button type="submit" variant="primary" size="md" disabled={processing}>{processing ? 'Menyimpan…' : 'Simpan tool'}</Button>
                        <ButtonLink href="/skills/tools" variant="secondary" size="md">Batal</ButtonLink>
                    </div>
                {/snippet}
            </Form>
        </div>
    </div>
</AdminLayout>
