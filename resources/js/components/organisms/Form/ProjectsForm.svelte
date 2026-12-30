<script lang="ts">
    import { Form } from "@inertiajs/svelte";
    import { untrack } from "svelte";

    import Badge from "@/components/atoms/Badge.svelte";
    import Button from "@/components/atoms/Button.svelte";
    import Icon from "@/components/atoms/Icon.svelte";
    import Input from "@/components/atoms/Input.svelte";
    import Select from "@/components/atoms/Select.svelte";
    import Textarea from "@/components/atoms/Textarea.svelte";
    import ConfirmDeleteButton from "@/components/molecules/ConfirmDeleteButton.svelte";
    import FormField from "@/components/molecules/FormField.svelte";
    import ProjectCover from "@/components/molecules/ProjectCover.svelte";
    import { dateInput, slugify } from "@/lib/format";
    import { fieldClass } from "@/lib/styles";
    import type { Experience, Project, Tool } from "@/types";

    interface Props {
        project: Project | null;
        tools: Tool[];
        experiences: Experience[];
        onsuccess?: () => void;
        onrefresh?: () => void;
        oncancel: () => void;
    }

    let { project, tools, experiences, onsuccess, onrefresh, oncancel }: Props =
        $props();

    const action = $derived(
        project ? `/projects/${project.slug}` : "/projects",
    );
    const method = $derived(project ? "put" : "post");
    const selectedToolIds = $derived(
        new Set((project?.tools ?? []).map((tool) => tool.id)),
    );
    const links = $derived(project?.links ?? []);
    const images = $derived(project?.images ?? []);
    const editBase = $derived(project ? `/projects/${project.slug}` : "");

    let imagePreviews = $state<Record<string, string>>({});
    let newImagePreview = $state("");

    function onImageFileChange(event: Event, key = "new") {
        const file = (event.currentTarget as HTMLInputElement).files?.[0];
        const url = file ? URL.createObjectURL(file) : "";

        if (key === "new") newImagePreview = url;
        else imagePreviews = { ...imagePreviews, [key]: url };
    }

    let titleValue = $state(untrack(() => project?.title ?? ""));
    let slugValue = $state(untrack(() => project?.slug ?? ""));
    let slugEdited = $state(untrack(() => Boolean(project)));

    function onTitleInput(event: Event) {
        titleValue = (event.currentTarget as HTMLInputElement).value;
        if (!slugEdited) slugValue = slugify(titleValue);
    }

    function onSlugInput(event: Event) {
        slugEdited = true;
        slugValue = (event.currentTarget as HTMLInputElement).value;
    }
</script>

<div class="mx-auto max-w-5xl">
    <div
        class="rounded-2xl border border-gray-200 bg-white p-6 shadow-xs sm:p-8 dark:border-gray-800 dark:bg-gray-900"
    >
        <div class="flex flex-wrap items-start justify-between gap-3">
            <div>
                <h1
                    class="text-xl font-semibold tracking-tight text-gray-900 dark:text-white"
                >
                    {project ? "Edit proyek" : "Tambah proyek"}
                </h1>
                <p class="mt-1 text-sm text-gray-500 dark:text-gray-400">
                    Slug menjadi URL publik: <span class="font-mono">
                        /projects/{slugValue || "slug-proyek"}
                    </span>
                </p>
            </div>
            {#if project?.is_featured}<Badge tone="warning">
                    Proyek unggulan
                </Badge>{/if}
        </div>

        <Form {action} {method} class="mt-6 space-y-5" onSuccess={onsuccess}>
            {#snippet children({ errors, processing })}
                <div class="grid gap-4 sm:grid-cols-2">
                    <FormField
                        label="Judul proyek"
                        name="title"
                        error={errors.title}
                        required
                    >
                        <Input
                            id="title"
                            name="title"
                            type="text"
                            value={titleValue}
                            oninput={onTitleInput}
                            required
                            invalid={Boolean(errors.title)}
                        />
                    </FormField>
                    <FormField
                        label="Slug"
                        name="slug"
                        error={errors.slug}
                        required
                        hint="Huruf kecil, angka, dan tanda hubung."
                    >
                        <Input
                            id="slug"
                            name="slug"
                            type="text"
                            value={slugValue}
                            oninput={onSlugInput}
                            required
                            invalid={Boolean(errors.slug)}
                        />
                    </FormField>
                </div>

                <FormField
                    label="Ringkasan"
                    name="overview"
                    error={errors.overview}
                    required
                    hint="Satu sampai dua kalimat yang tampil di kartu proyek."
                >
                    <Textarea
                        id="overview"
                        name="overview"
                        rows={2}
                        value={project?.overview ?? ""}
                        required
                        invalid={Boolean(errors.overview)}
                    ></Textarea>
                </FormField>

                <FormField
                    label="Deskripsi lengkap"
                    name="description"
                    error={errors.description}
                    required
                >
                    <Textarea
                        id="description"
                        name="description"
                        rows={8}
                        value={project?.description ?? ""}
                        required
                        invalid={Boolean(errors.description)}
                    ></Textarea>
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
                            value={dateInput(project?.start_date)}
                            required
                            invalid={Boolean(errors.start_date)}
                        />
                    </FormField>
                    <FormField
                        label="Tanggal selesai"
                        name="end_date"
                        error={errors.end_date}
                        hint="Kosongkan jika proyek masih berjalan."
                    >
                        <Input
                            id="end_date"
                            name="end_date"
                            type="date"
                            value={dateInput(project?.end_date)}
                            invalid={Boolean(errors.end_date)}
                        />
                    </FormField>
                </div>

                <div class="grid gap-4 sm:grid-cols-2">
                    <FormField
                        label="Kaitkan ke pengalaman"
                        name="experience_id"
                        error={errors.experience_id}
                        hint="Opsional — proyek dapat berdiri sendiri."
                    >
                        <Select
                            id="experience_id"
                            name="experience_id"
                            invalid={Boolean(errors.experience_id)}
                        >
                            <option value="">Tidak dikaitkan</option>
                            {#each experiences as experience}
                                <option
                                    value={experience.id}
                                    selected={project?.experience_id ===
                                        experience.id}
                                >
                                    {experience.role_title} — {experience.company_name}
                                </option>
                            {/each}
                        </Select>
                    </FormField>
                    <div class="flex items-end">
                        <label
                            class="flex w-full items-center gap-3 rounded-xl border border-gray-200 px-4 py-3 text-sm font-medium text-gray-700 dark:border-gray-700 dark:text-gray-200"
                        >
                            <input
                                id="is_featured"
                                name="is_featured"
                                type="checkbox"
                                value="1"
                                checked={project?.is_featured ?? false}
                                class="h-4 w-4 rounded border-gray-300 accent-primary-600"
                            />
                            <span>
                                Proyek unggulan
                                <span
                                    class="block text-xs font-normal text-gray-500 dark:text-gray-400"
                                >
                                    Ditampilkan lebih menonjol di beranda.
                                </span>
                            </span>
                        </label>
                    </div>
                </div>

                <FormField
                    label="Tools yang digunakan"
                    name="tool_ids"
                    error={errors.tool_ids}
                    hint="Pilih satu atau lebih teknologi untuk proyek ini."
                >
                    {#if tools.length === 0}
                        <p
                            class="rounded-lg border border-dashed border-gray-200 p-3 text-sm text-gray-500 dark:border-gray-700 dark:text-gray-400"
                        >
                            Belum ada tools. Tambahkan terlebih dahulu di menu
                            Tools.
                        </p>
                    {:else}
                        <div
                            class="grid max-h-56 gap-2 overflow-y-auto rounded-xl border border-gray-200 p-3 sm:grid-cols-2 dark:border-gray-700"
                        >
                            {#each tools as tool}
                                <label
                                    class="flex items-center gap-2.5 rounded-lg px-2 py-1.5 text-sm text-gray-700 hover:bg-gray-50 dark:text-gray-200 dark:hover:bg-gray-800"
                                >
                                    <input
                                        type="checkbox"
                                        name="tool_ids[]"
                                        value={tool.id}
                                        checked={selectedToolIds.has(tool.id)}
                                        class="h-4 w-4 rounded border-gray-300 accent-primary-600"
                                    />
                                    <span class="truncate">{tool.name}</span>
                                </label>
                            {/each}
                        </div>
                    {/if}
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
                        {processing
                            ? "Menyimpan…"
                            : project
                              ? "Simpan proyek"
                              : "Tambah proyek"}
                    </Button>
                    <Button
                        type="button"
                        variant="secondary"
                        size="md"
                        onclick={oncancel}
                    >
                        Batal
                    </Button>
                    {#if project}
                        <a
                            href="/projects/{project.slug}"
                            target="_blank"
                            rel="noreferrer"
                            class="inline-flex items-center gap-1.5 px-2 text-sm font-medium text-gray-500 hover:text-primary-700 dark:text-gray-400 dark:hover:text-primary-300"
                        >
                            <Icon name="external" class="h-4 w-4" />
                            Lihat di situs
                        </a>
                    {/if}
                </div>
            {/snippet}
        </Form>
    </div>

    {#if project}
        <div class="mt-6 grid gap-6 lg:grid-cols-2">
            <section
                class="rounded-2xl border border-gray-200 bg-white p-6 shadow-xs dark:border-gray-800 dark:bg-gray-900"
            >
                <div class="mb-4 flex items-center justify-between gap-2">
                    <div>
                        <h2
                            class="text-base font-semibold text-gray-900 dark:text-white"
                        >
                            Tautan proyek
                        </h2>
                        <p class="text-sm text-gray-500 dark:text-gray-400">
                            Demo, repositori, atau studi kasus eksternal.
                        </p>
                    </div>
                    <Badge tone="neutral">{links.length}</Badge>
                </div>

                {#if links.length === 0}
                    <p
                        class="rounded-xl border border-dashed border-gray-200 p-4 text-sm text-gray-500 dark:border-gray-700 dark:text-gray-400"
                    >
                        Belum ada tautan.
                    </p>
                {:else}
                    <ul class="space-y-2">
                        {#each links as link}
                            <li
                                class="flex items-center justify-between gap-3 rounded-xl border border-gray-100 px-3.5 py-2.5 dark:border-gray-800"
                            >
                                <div class="min-w-0">
                                    <p
                                        class="truncate text-sm font-medium text-gray-900 dark:text-white"
                                    >
                                        {link.label}
                                    </p>
                                    <a
                                        href={link.url}
                                        target="_blank"
                                        rel="noreferrer"
                                        class="block truncate text-xs text-primary-700 hover:underline dark:text-primary-300"
                                    >
                                        {link.url}
                                    </a>
                                </div>
                                <ConfirmDeleteButton
                                    href="{editBase}/links/{link.id}"
                                    label="Hapus"
                                    message="Hapus tautan ini dari proyek?"
                                    onsuccess={onrefresh}
                                />
                            </li>
                        {/each}
                    </ul>
                {/if}

                <Form
                    action="{editBase}/links"
                    method="post"
                    errorBag="link"
                    class="mt-5 space-y-3 border-t border-gray-100 pt-5 dark:border-gray-800"
                    onSuccess={onrefresh}
                >
                    {#snippet children({ errors, processing })}
                        <p
                            class="text-sm font-semibold text-gray-900 dark:text-white"
                        >
                            Tambah tautan
                        </p>
                        <div class="grid gap-3 sm:grid-cols-2">
                            <FormField
                                label="Label"
                                name="link_label"
                                error={errors.label}
                                required
                            >
                                <Input
                                    id="link_label"
                                    name="label"
                                    type="text"
                                    placeholder="Repositori GitHub"
                                    required
                                    invalid={Boolean(errors.label)}
                                />
                            </FormField>
                            <FormField
                                label="URL"
                                name="link_url"
                                error={errors.url}
                                required
                            >
                                <Input
                                    id="link_url"
                                    name="url"
                                    type="url"
                                    placeholder="https://…"
                                    required
                                    invalid={Boolean(errors.url)}
                                />
                            </FormField>
                        </div>
                        <Button
                            type="submit"
                            variant="secondary"
                            size="sm"
                            disabled={processing}
                        >
                            {processing ? "Menyimpan…" : "Tambah tautan"}
                        </Button>
                    {/snippet}
                </Form>
            </section>

            <section
                class="rounded-2xl border border-gray-200 bg-white p-6 shadow-xs dark:border-gray-800 dark:bg-gray-900"
            >
                <div class="mb-4 flex items-center justify-between gap-2">
                    <div>
                        <h2
                            class="text-base font-semibold text-gray-900 dark:text-white"
                        >
                            Galeri gambar
                        </h2>
                        <p class="text-sm text-gray-500 dark:text-gray-400">
                            Maksimal satu gambar cover per proyek.
                        </p>
                    </div>
                    <Badge tone="neutral">{images.length}</Badge>
                </div>

                {#if images.length === 0}
                    <p
                        class="rounded-xl border border-dashed border-gray-200 p-4 text-sm text-gray-500 dark:border-gray-700 dark:text-gray-400"
                    >
                        Belum ada gambar.
                    </p>
                {:else}
                    <div class="space-y-4">
                        {#each images as image}
                            <div
                                class="overflow-hidden rounded-xl border border-gray-100 dark:border-gray-800"
                            >
                                <ProjectCover
                                    src={imagePreviews[image.id] ||
                                        image.image_url}
                                    title={image.caption ?? project.title}
                                    class="aspect-[16/9] max-h-44"
                                />
                                <Form
                                    action="{editBase}/images/{image.id}"
                                    method="put"
                                    errorBag="image"
                                    enctype="multipart/form-data"
                                    class="space-y-3 p-4"
                                    onSuccess={onrefresh}
                                >
                                    {#snippet children({ errors, processing })}
                                        <div
                                            class="flex items-center justify-between gap-2"
                                        >
                                            <span
                                                class="text-xs font-semibold tracking-wide text-gray-500 uppercase dark:text-gray-400"
                                            >
                                                Gambar
                                            </span>
                                            {#if image.is_cover}<Badge
                                                    tone="warning"
                                                >
                                                    Cover
                                                </Badge>{/if}
                                        </div>
                                        <FormField
                                            label="Ganti gambar"
                                            name="image_{image.id}"
                                            error={errors.image}
                                            hint="Biarkan kosong jika tidak mengganti gambar."
                                        >
                                            <input
                                                id="image_{image.id}"
                                                name="image"
                                                type="file"
                                                accept="image/png,image/jpeg,image/webp,image/gif"
                                                onchange={(event) =>
                                                    onImageFileChange(
                                                        event,
                                                        image.id,
                                                    )}
                                                class="{fieldClass} file:mr-3 file:rounded-md file:border-0 file:bg-gray-100 file:px-3 file:py-1.5 file:text-sm file:font-medium file:text-gray-700 dark:file:bg-gray-800 dark:file:text-gray-200"
                                            />
                                        </FormField>
                                        <div class="grid gap-3 sm:grid-cols-2">
                                            <FormField
                                                label="Keterangan"
                                                name="caption_{image.id}"
                                                error={errors.caption}
                                            >
                                                <Input
                                                    id="caption_{image.id}"
                                                    name="caption"
                                                    type="text"
                                                    value={image.caption ?? ""}
                                                    invalid={Boolean(
                                                        errors.caption,
                                                    )}
                                                />
                                            </FormField>
                                            <FormField
                                                label="Urutan"
                                                name="order_{image.id}"
                                                error={errors.display_order}
                                            >
                                                <Input
                                                    id="order_{image.id}"
                                                    name="display_order"
                                                    type="number"
                                                    min="0"
                                                    value={String(
                                                        image.display_order,
                                                    )}
                                                    invalid={Boolean(
                                                        errors.display_order,
                                                    )}
                                                />
                                            </FormField>
                                        </div>
                                        <div
                                            class="flex flex-wrap items-center justify-between gap-3"
                                        >
                                            <label
                                                class="flex items-center gap-2 text-sm text-gray-700 dark:text-gray-200"
                                            >
                                                <input
                                                    type="checkbox"
                                                    name="is_cover"
                                                    value="1"
                                                    checked={image.is_cover}
                                                    class="h-4 w-4 rounded border-gray-300 accent-primary-600"
                                                />
                                                Jadikan cover
                                            </label>
                                            <div
                                                class="flex items-center gap-2"
                                            >
                                                <Button
                                                    type="submit"
                                                    variant="secondary"
                                                    size="xs"
                                                    disabled={processing}
                                                >
                                                    {processing
                                                        ? "Menyimpan…"
                                                        : "Simpan gambar"}
                                                </Button>
                                                <ConfirmDeleteButton
                                                    href="{editBase}/images/{image.id}"
                                                    label="Hapus"
                                                    message="Hapus gambar ini dari proyek?"
                                                    onsuccess={onrefresh}
                                                />
                                            </div>
                                        </div>
                                    {/snippet}
                                </Form>
                            </div>
                        {/each}
                    </div>
                {/if}

                <Form
                    action="{editBase}/images"
                    method="post"
                    errorBag="image"
                    enctype="multipart/form-data"
                    class="mt-5 space-y-3 border-t border-gray-100 pt-5 dark:border-gray-800"
                    onSuccess={onrefresh}
                >
                    {#snippet children({ errors, processing })}
                        <p
                            class="text-sm font-semibold text-gray-900 dark:text-white"
                        >
                            Tambah gambar
                        </p>
                        {#if newImagePreview}
                            <ProjectCover
                                src={newImagePreview}
                                title="Pratinjau gambar baru"
                                class="aspect-[16/9] max-h-44"
                            />
                        {/if}
                        <FormField
                            label="Gambar"
                            name="new_image"
                            error={errors.image}
                            required
                            hint="Gambar JPG, PNG, WebP, atau GIF — maksimal 2 MB."
                        >
                            <input
                                id="new_image"
                                name="image"
                                type="file"
                                accept="image/png,image/jpeg,image/webp,image/gif"
                                required
                                onchange={(event) => onImageFileChange(event)}
                                class="{fieldClass} file:mr-3 file:rounded-md file:border-0 file:bg-gray-100 file:px-3 file:py-1.5 file:text-sm file:font-medium file:text-gray-700 dark:file:bg-gray-800 dark:file:text-gray-200"
                            />
                        </FormField>
                        <div class="grid gap-3 sm:grid-cols-2">
                            <FormField
                                label="Keterangan"
                                name="new_image_caption"
                                error={errors.caption}
                            >
                                <Input
                                    id="new_image_caption"
                                    name="caption"
                                    type="text"
                                    placeholder="Opsional"
                                    invalid={Boolean(errors.caption)}
                                />
                            </FormField>
                            <FormField
                                label="Urutan"
                                name="new_image_order"
                                error={errors.display_order}
                            >
                                <Input
                                    id="new_image_order"
                                    name="display_order"
                                    type="number"
                                    min="0"
                                    value="0"
                                    invalid={Boolean(errors.display_order)}
                                />
                            </FormField>
                        </div>
                        <label
                            class="flex items-center gap-2 text-sm text-gray-700 dark:text-gray-200"
                        >
                            <input
                                type="checkbox"
                                name="is_cover"
                                value="1"
                                class="h-4 w-4 rounded border-gray-300 accent-primary-600"
                            />
                            Jadikan cover
                        </label>
                        <Button
                            type="submit"
                            variant="secondary"
                            size="sm"
                            disabled={processing}
                        >
                            {processing ? "Menyimpan…" : "Tambah gambar"}
                        </Button>
                    {/snippet}
                </Form>
            </section>
        </div>
    {/if}
</div>
