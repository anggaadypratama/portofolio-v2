<script lang="ts">
    import { router } from "@inertiajs/svelte";

    import Button from "@/components/atoms/Button.svelte";

    interface Props {
        href: string;
        label?: string;
        message?: string;
        size?: "xs" | "sm" | "md";
        onsuccess?: () => void;
    }

    let {
        href,
        label = "Hapus",
        message = "Yakin ingin menghapus data ini? Tindakan ini dapat dipulihkan oleh administrator.",
        size = "xs",
        onsuccess,
    }: Props = $props();

    function remove() {
        if (window.confirm(message)) {
            router.delete(href, {
                preserveScroll: true,
                onSuccess: () => onsuccess?.(),
            });
        }
    }
</script>

<Button variant="danger" {size} onclick={remove}>{label}</Button>
