<script lang="ts">
    import { Form, usePage } from '@inertiajs/svelte';

    import Button from '@/components/atoms/Button.svelte';
    import Icon from '@/components/atoms/Icon.svelte';
    import Input from '@/components/atoms/Input.svelte';
    import FormField from '@/components/molecules/FormField.svelte';
    import AuthLayout from '@/components/templates/AuthLayout.svelte';
    import type { SharedProps } from '@/types';

    const page = usePage();
    const shared = $derived(page.props as unknown as SharedProps);
    const appName = $derived(shared.name ?? 'Portofolio');
</script>

<AuthLayout>
    <div class="mb-6 text-center">
        <span class="mx-auto inline-flex items-center gap-2.5">
            <span class="flex h-10 w-10 items-center justify-center rounded-xl bg-gray-900 text-sm font-bold text-white dark:bg-white dark:text-gray-900">
                {appName.slice(0, 1).toUpperCase()}
            </span>
            <span class="text-sm font-semibold tracking-tight text-gray-900 dark:text-white">{appName}</span>
        </span>
    </div>

    <div class="rounded-2xl border border-gray-200 bg-white p-6 shadow-lg shadow-primary-950/5 sm:p-8 dark:border-gray-800 dark:bg-gray-900">
        <h1 class="text-xl font-semibold tracking-tight text-gray-900 dark:text-white">Masuk ke area admin</h1>
        <p class="mt-1.5 text-sm text-gray-500 dark:text-gray-400">Gunakan email dan kata sandi administrator.</p>

        <Form action="/auth/login" method="post" errorBag="login" class="mt-6">
            {#snippet children({ errors, processing })}
                <div class="space-y-5">
                    <FormField label="Email" name="email" error={errors.email} required>
                        <Input
                            id="email"
                            name="email"
                            type="email"
                            autocomplete="username"
                            placeholder="anda@example.com"
                            required
                            invalid={Boolean(errors.email)}
                        />
                    </FormField>

                    <FormField label="Kata sandi" name="password" error={errors.password} required>
                        <Input
                            id="password"
                            name="password"
                            type="password"
                            autocomplete="current-password"
                            placeholder="••••••••"
                            required
                            invalid={Boolean(errors.password)}
                        />
                    </FormField>

                    <label class="flex items-center gap-2.5 text-sm text-gray-600 dark:text-gray-400">
                        <input
                            name="remember"
                            type="checkbox"
                            value="1"
                            class="h-4 w-4 rounded border-gray-300 accent-primary-600 dark:border-gray-600"
                        />
                        Ingat saya di perangkat ini
                    </label>

                    <Button type="submit" variant="primary" size="md" disabled={processing} class="w-full">
                        <span class="inline-flex items-center gap-2">
                            <Icon name="lock" class="h-4 w-4" />
                            {processing ? 'Memproses…' : 'Masuk'}
                        </span>
                    </Button>
                </div>
            {/snippet}
        </Form>
    </div>

    <p class="mt-6 text-center text-xs text-gray-500 dark:text-gray-400">
        Hanya administrator yang dapat mengakses area ini.
    </p>
</AuthLayout>
