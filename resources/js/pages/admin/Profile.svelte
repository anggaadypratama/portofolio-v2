<script lang="ts">
    import { Form, usePage } from "@inertiajs/svelte";
    import { untrack } from "svelte";

    import Avatar from "@/components/atoms/Avatar.svelte";
    import Button from "@/components/atoms/Button.svelte";
    import Input from "@/components/atoms/Input.svelte";
    import Textarea from "@/components/atoms/Textarea.svelte";
    import FormField from "@/components/molecules/FormField.svelte";
    import type { Profile, SharedProps } from "@/types";

    interface Props {
        profile: Profile | null;
    }

    let { profile }: Props = $props();

    const page = usePage();
    const shared = $derived(page.props as unknown as SharedProps);
    const user = $derived(shared.auth?.user ?? null);

    let avatarUrl = $state(untrack(() => profile?.avatar_url ?? ""));
    const displayName = $derived(
        user?.name ?? profile?.user?.name ?? "Pemilik portofolio",
    );
</script>

<div class="grid gap-6 lg:grid-cols-[1.3fr_0.7fr]">
    <div
        class="rounded-2xl border border-gray-200 bg-white p-6 shadow-xs dark:border-gray-800 dark:bg-gray-900"
    >
        <div class="mb-5">
            <h2
                class="text-lg font-semibold tracking-tight text-gray-900 dark:text-white"
            >
                Profil pemilik
            </h2>
            <p class="mt-1 text-sm text-gray-500 dark:text-gray-400">
                {profile
                    ? "Perbarui headline, narasi, lokasi, dan avatar yang tampil di seksi #profil."
                    : "Belum ada profil tersimpan. Isi formulir lalu simpan untuk membuat profil."}
            </p>
        </div>

        <Form action="/profile" method="put" class="space-y-5">
            {#snippet children({ errors, processing })}
                <FormField
                    label="Headline"
                    name="headline"
                    error={errors.headline}
                    required
                    hint="Contoh: Frontend Engineer · Atomic Design & Web Performance"
                >
                    <Input
                        id="headline"
                        name="headline"
                        type="text"
                        value={profile?.headline ?? ""}
                        required
                        invalid={Boolean(errors.headline)}
                    />
                </FormField>

                <FormField
                    label="Tentang"
                    name="about"
                    error={errors.about}
                    required
                    hint="Narasi singkat profil — tampil sebagai paragraf di beranda."
                >
                    <Textarea
                        id="about"
                        name="about"
                        rows={6}
                        value={profile?.about ?? ""}
                        required
                        invalid={Boolean(errors.about)}
                    ></Textarea>
                </FormField>

                <div class="grid gap-4 sm:grid-cols-2">
                    <FormField
                        label="Lokasi"
                        name="location"
                        error={errors.location}
                        required
                    >
                        <Input
                            id="location"
                            name="location"
                            type="text"
                            value={profile?.location ?? ""}
                            required
                            invalid={Boolean(errors.location)}
                        />
                    </FormField>
                    <FormField
                        label="Avatar"
                        name="avatar"
                        error={errors.avatar}
                        hint="Opsional — unggah gambar JPG/PNG/WebP, maksimal 2 MB."
                    >
                        <Input
                            id="avatar"
                            name="avatar"
                            type="file"
                            accept="image/*"
                            oninput={(event) => {
                                const input =
                                    event.currentTarget as HTMLInputElement;
                                const file = input.files?.[0];
                                if (file) avatarUrl = URL.createObjectURL(file);
                            }}
                            invalid={Boolean(errors.avatar)}
                        />
                    </FormField>
                </div>

                <div
                    class="flex flex-wrap items-center gap-2 border-t border-gray-100 pt-5 dark:border-gray-800"
                >
                    <Button
                        type="submit"
                        variant="primary"
                        size="md"
                        disabled={processing}
                    >
                        {processing ? "Menyimpan…" : "Simpan profil"}
                    </Button>
                    <span class="text-xs text-gray-500 dark:text-gray-400">
                        Perubahan langsung tersimpan.
                    </span>
                </div>
            {/snippet}
        </Form>
    </div>

    <div class="space-y-6">
        <div
            class="rounded-2xl border border-gray-200 bg-white p-6 text-center shadow-xs dark:border-gray-800 dark:bg-gray-900"
        >
            <p
                class="text-xs font-semibold tracking-[0.14em] text-gray-400 uppercase dark:text-gray-500"
            >
                Pratinjau
            </p>
            <Avatar
                src={avatarUrl}
                name={displayName}
                class="mx-auto mt-5 h-32 w-32 text-3xl"
                shapeClass="rounded-3xl"
            />
            <h3
                class="mt-4 text-lg font-semibold text-gray-900 dark:text-white"
            >
                {displayName}
            </h3>
            <p class="mt-1 text-sm text-primary-700 dark:text-primary-300">
                {profile?.headline || "Headline belum diisi"}
            </p>
            <p class="mt-2 text-xs text-gray-500 dark:text-gray-400">
                {profile?.location || "Lokasi belum diisi"}
            </p>
        </div>
        <div
            class="rounded-2xl border border-gray-200 bg-white p-5 text-sm shadow-xs dark:border-gray-800 dark:bg-gray-900"
        >
            <h3 class="text-sm font-semibold text-gray-900 dark:text-white">
                Akun administrator
            </h3>
            <dl class="mt-3 space-y-2 text-sm">
                <div class="flex justify-between gap-3">
                    <dt class="text-gray-500 dark:text-gray-400">Nama</dt>
                    <dd
                        class="text-right font-medium text-gray-800 dark:text-gray-200"
                    >
                        {user?.name}
                    </dd>
                </div>
                <div class="flex justify-between gap-3">
                    <dt class="text-gray-500 dark:text-gray-400">Email</dt>
                    <dd
                        class="truncate text-right font-medium text-gray-800 dark:text-gray-200"
                    >
                        {user?.email}
                    </dd>
                </div>
            </dl>
        </div>
    </div>
</div>
