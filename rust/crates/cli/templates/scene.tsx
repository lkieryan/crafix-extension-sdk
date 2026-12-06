import { mount, cleanup, computed, effect, untracked, signal, View, Text, Image, Scroll, List, type ViewRef } from 'nsh';
import { Button } from 'nsh/base';
import { definePlaybackScene, createSceneClock, activeLyricsLine, type SceneLyricsLine, type SceneQueueItem } from 'crafyx-extension-ui/scene';

const Scene = definePlaybackScene(scene => {
  const lyrics = signal<readonly SceneLyricsLine[]>([]);
  const queue = signal<readonly SceneQueueItem[]>([]);
  const cover = signal<{ source: string; loaded: () => void; failed: () => void } | null>(null);
  let root: ViewRef | undefined;
  const position = createSceneClock(scene);
  const document = computed(() => [scene.state().track?.identity, scene.state().lyrics.version, scene.state().queue.version, scene.state().track?.cover_handle].join('\0'));
  const activeLine = computed(() => activeLyricsLine(lyrics(), position()));
  const compact = () => scene.settings().values.compact === true;
  const accent = () => typeof scene.settings().values.accent === 'string' ? scene.settings().values.accent as string : '#a7d8d0';
  const foreground = () => scene.environment().color_scheme === 'dark' ? '#f0f6f5' : '#193531';
  const focusBackground = () => scene.environment().color_scheme === 'dark' ? '#304b47' : '#d9ebe5';
  const run = (operation: Promise<unknown>) => operation.catch(cause => console.warn('Scene operation failed', cause instanceof Error ? cause.message : 'unknown'));
  const artwork = () => {
    const image = cover();
    return image ? <Image src={image.source} onLoad={image.loaded} onError={image.failed} accessibilityElementsHidden style={{ width: 240, height: 240, borderRadius: 8, objectFit: 'cover' }} /> : null;
  };

  effect(() => {
    document();
    let cancelled = false;
    let cancelImage: (() => void) | undefined;
    cleanup(() => { cancelled = true; cancelImage?.(); });
    untracked(() => {
      lyrics.set([]); queue.set([]); cover.set(null);
      const handle = scene.state().track?.cover_handle;
      Promise.all([scene.lyrics.readAll(), scene.queue.readAll(), handle ? scene.resolveResource(handle) : Promise.resolve(null)]).then(async ([lines, items, source]) => {
        if (cancelled) return;
        lyrics.set(lines); queue.set(items);
        if (source !== null) {
          await new Promise<void>((resolve, reject) => {
            cancelImage = resolve;
            cover.set({ source, loaded: resolve, failed: () => reject(new Error('Scene cover could not load')) });
          });
        }
        if (cancelled) return;
        if (!root) throw new Error('Scene root is not attached');
        const layout = await root.measure();
        if (cancelled || layout === null) return;
        await scene.ready();
      }).catch(cause => { if (!cancelled) console.warn('Scene initial data unavailable', cause instanceof Error ? cause.message : 'unknown'); });
    });
  });

  return <View ref={view => { root = view; }} style={{ flex: 1, flexDirection: 'row', gap: 40, paddingTop: scene.environment().host_controls_insets.top + 32, paddingLeft: scene.environment().host_controls_insets.left + 40, paddingRight: scene.environment().host_controls_insets.right + 40, paddingBottom: Math.max(scene.environment().bottom_reserve, scene.environment().host_controls_insets.bottom) + 24, backgroundColor: scene.environment().color_scheme === 'dark' ? '#152626' : '#f2f7f5' }}>
    <View style={{ width: 240, gap: 16, justifyContent: 'center' }}>
      {artwork()}
      <Text style={{ color: foreground(), fontSize: 22, fontWeight: '600' }}>{scene.state().track?.title ?? '没有正在播放的歌曲'}</Text>
      <Text style={{ color: foreground(), opacity: 0.7 }}>{scene.state().track?.artists.join(' / ') ?? ''}</Text>
      <Text style={{ color: foreground(), opacity: 0.6 }}>{scene.state().track?.album ?? ''}</Text>
      <Text style={{ color: foreground(), opacity: 0.6 }}>{`${Math.floor(position() / 60000)}:${String(Math.floor(position() / 1000) % 60).padStart(2, '0')}`}</Text>
      <Button accessibilityLabel={compact() ? '宽松排版' : '紧凑排版'} onPress={() => run(scene.updateSettings({ ...scene.settings().values, compact: !compact() }))} focusVisibleStyle={{ backgroundColor: focusBackground(), borderRadius: 4 }} style={{ paddingVertical: 8 }}>
        <Text style={{ color: accent() }}>{compact() ? '宽松排版' : '紧凑排版'}</Text>
      </Button>
    </View>
    <Scroll style={{ flex: 1, minWidth: 0 }}>
      {scene.environment().view === 'lyrics' ? <List each={lyrics()} viewport="parent" keyExtractor={line => line.id} estimatedItemSize={compact() ? 62 : 90} empty={<Text style={{ color: foreground(), opacity: 0.6 }}>暂无歌词</Text>}>
        {(line, index) => <Button accessibilityLabel={line().text} disabled={line().start_ms === null || !scene.state().capabilities.includes('seek')} selected={index() === activeLine()} onPress={() => { const startMs = line().start_ms; if (startMs !== null) void run(scene.playback.seek(startMs)); }} focusVisibleStyle={{ backgroundColor: focusBackground(), borderRadius: 4 }} style={{ paddingVertical: compact() ? 10 : 20, gap: 8 }}>
          <Text style={{ color: index() === activeLine() ? accent() : foreground(), opacity: index() === activeLine() ? 1 : 0.6, fontSize: 25 * scene.state().lyrics_preferences.font_scale, lineHeight: 36 * scene.state().lyrics_preferences.font_scale }}>{line().text}</Text>
          {scene.state().lyrics_preferences.translation && line().translation ? <Text style={{ color: foreground(), opacity: 0.6, fontSize: 15 * scene.state().lyrics_preferences.font_scale }}>{line().translation}</Text> : null}
          {scene.state().lyrics_preferences.phonetic && line().phonetic ? <Text style={{ color: foreground(), opacity: 0.6, fontSize: 14 * scene.state().lyrics_preferences.font_scale }}>{line().phonetic}</Text> : null}
        </Button>}
      </List> : <List each={queue()} viewport="parent" keyExtractor={item => item.item_id} estimatedItemSize={compact() ? 58 : 78} empty={<Text style={{ color: foreground(), opacity: 0.6 }}>播放队列为空</Text>}>
        {item => <Button accessibilityLabel={`播放 ${item().track.title}`} disabled={!scene.state().capabilities.includes('start_queue_item')} selected={item().item_id === scene.state().queue.current_item_id} onPress={() => run(scene.playback.startQueueItem(item().item_id))} focusVisibleStyle={{ backgroundColor: focusBackground(), borderRadius: 4 }} style={{ paddingVertical: compact() ? 10 : 18, gap: 6 }}>
          <Text style={{ color: item().item_id === scene.state().queue.current_item_id ? accent() : foreground(), fontSize: 18 }}>{item().track.title}</Text>
          <Text style={{ color: foreground(), opacity: 0.6 }}>{item().track.artists.join(' / ')}</Text>
        </Button>}
      </List>}
    </Scroll>
  </View>;
});

mount(Scene);
