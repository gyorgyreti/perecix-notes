<script lang="ts">
  const paths = {
    plus: 'M12 5v14M5 12h14',
    check: 'm5 12 5 5 9-10',
    x: 'M6 6l12 12M18 6 6 18',
    note: 'M5 4h14v10l-6 6H5zM19 14h-6v6',
    'eye-off': 'M3 3l18 18M10.6 5.1A10 10 0 0 1 12 5c6.5 0 10 7 10 7a17 17 0 0 1-3.2 4M6.6 6.6C3.8 8.4 2 12 2 12s3.5 7 10 7a9.6 9.6 0 0 0 5.4-1.6M9.9 9.9a3 3 0 0 0 4.2 4.2',
    eye: 'M2 12s3.5-7 10-7 10 7 10 7-3.5 7-10 7S2 12 2 12zM12 9a3 3 0 1 0 0 6 3 3 0 0 0 0-6z',
    trash: 'M4 7h16M10 11v6M14 11v6M6 7l1 13h10l1-13M9 7V4h6v3',
    sliders: 'M4 7h9M17 7h3M4 17h3M11 17h9M15 5v4M9 15v4',
    grid: 'M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM13 13h7v7h-7z',
    through: 'M5 3l5.5 15 2.2-6.3L19 9.5zM14 14l5 5',
    cloud: 'M7 18a5 5 0 1 1 .9-9.9A6 6 0 0 1 19 10a4 4 0 0 1 0 8z',
    settings: 'M4 6h10M18 6h2M16 4v4M4 12h2M10 12h10M8 10v4M4 18h8M16 18h4M14 16v4',
    back: 'M15 5l-7 7 7 7',
    edit: 'M4 20l1-4L16 5l3 3L8 19z',
    search: 'M11 18a7 7 0 1 0 0-14 7 7 0 0 0 0 14zM16 16l4.5 4.5',
    home: 'M4 11l8-7 8 7v9h-5v-6H9v6H4z',
    pin: 'M9 4h6l-1 6 3 3H7l3-3-1-6zM12 13v7',
    list: 'M10 6h10M10 12h10M10 18h10M4 6l1.2 1.2L7.4 5M4 12l1.2 1.2L7.4 11M4 18l1.2 1.2L7.4 17',
    table: 'M4 5h16v14H4zM4 10h16M10 10v9',
    clock: 'M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM12 7v5l3 2',
    bell: 'M6 16v-5a6 6 0 0 1 12 0v5l2 2H4zM10 21h4',
    repeat: 'M4 11a7 7 0 0 1 12-4l3 3M19 5v5h-5M20 13a7 7 0 0 1-12 4l-3-3M5 19v-5h5',
    fold: 'M4 9h16M4 15h16M9 5l3-2 3 2M9 19l3 2 3-2',
    restore: 'M3 12a9 9 0 1 0 3-6.7L3 8M3 3v5h5',
  };
  let { name, size = 16 }: { name: keyof typeof paths; size?: number } = $props();
</script>

<svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d={paths[name]} /></svg>
