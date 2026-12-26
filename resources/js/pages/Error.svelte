<script lang="ts">
    interface Props {
        error: {
            status: number;
            message: string;
        };
    }

    let { error }: Props = $props();
</script>

<div class="flex min-h-screen items-center justify-center bg-gray-50 px-5 dark:bg-gray-950">
    <main class="w-full max-w-md rounded-2xl border border-gray-200 bg-white p-8 text-center shadow-sm dark:border-gray-800 dark:bg-gray-900">
        <span class="mx-auto flex h-14 w-14 items-center justify-center rounded-2xl bg-primary-50 text-primary-600 dark:bg-primary-950 dark:text-primary-300">
            <span class="text-lg font-bold">{error.status}</span>
        </span>
        <h1 class="mt-5 text-xl font-semibold tracking-tight text-gray-900 dark:text-white">
            {error.status === 404 ? 'Halaman tidak ditemukan' : 'Terjadi kesalahan'}
        </h1>
        <p class="mt-2 text-sm leading-relaxed text-gray-500 dark:text-gray-400">{error.message}</p>
        <a
            href="/"
            class="mt-6 inline-flex items-center justify-center rounded-lg bg-gray-900 px-4 py-2.5 text-sm font-medium text-white transition hover:bg-gray-700 dark:bg-white dark:text-gray-900 dark:hover:bg-gray-200"
        >
            Kembali
        </a>
    </main>
</div>
