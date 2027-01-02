<script lang="ts" module>
  const shapes = {
    sound: 'M4 9.5v5h3.5L12 18.5v-13L7.5 9.5ZM15.5 9a4.2 4.2 0 0 1 0 6M18 6.5a8 8 0 0 1 0 11',
    stop: 'M7 7h10v10H7Z',
    pause: 'M7 6h3.2v12H7ZM13.8 6H17v12h-3.2Z',
    play: 'M8 5.5v13l10.5-6.5Z',
    previous: 'M14.5 6 8.5 12l6 6',
    next: 'M9.5 6l6 6-6 6',
    down: 'M7 10l5 5 5-5',
    picture: 'M4 5h16v14H4ZM4 16l5-5 4.5 4.5L16 13l4 4M15.5 9.2v.1',
    colours: 'M12 4a8 8 0 1 0 0 16c1.6 0 2-1 1.6-2-.5-1.3.3-2.5 1.9-2.5H17a3 3 0 0 0 3-3C20 7.5 16.4 4 12 4ZM8 11.5v.1M10.5 8v.1M14.5 8v.1',
    arabic: 'M5 10c0 4 3 6 7 6s7-2 7-6M12 19.5v.1',
    letters: 'M5 18 10 6l5 12M6.7 14h6.6M17 11.5h3M18.5 10v8',
    check: 'M5.5 12.5 10 17l8.5-10',
    cards: 'M4 8h12v11H4ZM8 8V5h12v11h-4',
    list: 'M9 7h11M9 12h11M9 17h11M4.5 7v.1M4.5 12v.1M4.5 17v.1',
    rows: 'M4 5h16v14H4ZM4 12h16',
    columns: 'M4 5h16v14H4ZM12 5v14',
    grammar: 'M12 5v4M12 9H6v4M12 9h6v4M4 13h4v5H4ZM16 13h4v5h-4Z',
    languages: 'M4 6h9M8.5 4v2M11.5 6c-.7 3.6-3.3 6.3-7 8M6 9c1.2 2.2 3 3.9 5.5 5M12.5 20l4-10 4 10M14 16.5h5',
    edit: 'M4.5 19.5l1-4.5L16 4.5l3.5 3.5L9 18.5ZM13.5 7l3.5 3.5',
    settings: 'M12 9a3 3 0 1 0 0 6 3 3 0 0 0 0-6ZM12 5.5a6.5 6.5 0 1 0 0 13 6.5 6.5 0 0 0 0-13ZM12 5.5V3M12 21v-2.5M5.5 12H3M21 12h-2.5M7.4 7.4 5.6 5.6M18.4 18.4l-1.8-1.8M7.4 16.6l-1.8 1.8M18.4 5.6l-1.8 1.8',
    memory: 'M6 4h12v16l-6-4-6 4Z',
  };
  export type IconName = keyof typeof shapes;
</script>

<script lang="ts">
  let { name, size = 20 }: { name: IconName; size?: number } = $props();
</script>

<svg
  viewBox="0 0 24 24" width={size} height={size} aria-hidden="true"
  fill={['play', 'pause', 'stop'].includes(name) ? 'currentColor' : 'none'}
  stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"
><path d={shapes[name]} /></svg>
