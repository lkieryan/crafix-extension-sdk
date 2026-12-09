import { mount, signal, View, Text } from 'nsh';
import { connectPlaybackScene } from 'crafyx-extension-ui/scene';

function App() {
  const scene = connectPlaybackScene();
  const result = signal('connected');
  const run = (operation: Promise<unknown>, success: string) => operation.then(() => result.set(success), cause => result.set(cause.code ?? 'error'));
  return <View>
    <Text>{result()}</Text>
    <Text>{`track ${scene.state().track?.title ?? 'none'}`}</Text>
    <Text>{`locale ${scene.environment().locale}`}</Text>
    <Text>{`compact ${scene.settings().values.compact}`}</Text>
    <Text>{`error ${scene.error()?.code ?? 'none'}`}</Text>
    <View onPress={() => run(scene.ready(), 'ready')}><Text>Ready</Text></View>
    <View onPress={() => scene.lyrics.readAll().then(lines => result.set(`lyrics ${lines.length} ${lines.at(-1)?.text}`), cause => result.set(cause.code))}><Text>Read lyrics</Text></View>
    <View onPress={() => scene.queue.readAll().then(items => result.set(`queue ${items.length} ${items.at(-1)?.item_id}`), cause => result.set(cause.code))}><Text>Read queue</Text></View>
    <View onPress={() => run(scene.playback.seek(2500), 'seek accepted')}><Text>Seek</Text></View>
    <View onPress={() => run(scene.playback.next(), 'next accepted')}><Text>Next</Text></View>
    <View onPress={() => run(scene.playback.startQueueItem('item-2'), 'queue accepted')}><Text>Start item</Text></View>
    <View onPress={() => run(scene.updateSettings({ compact: true }), 'settings saved')}><Text>Save setting</Text></View>
    <View onPress={() => scene.resolveResource('cover-1').then(source => result.set(source), cause => result.set(cause.code))}><Text>Cover</Text></View>
    <View onPress={() => { scene.dispose(); result.set('disposed'); }}><Text>Dispose</Text></View>
    <View onPress={() => { const request = run(scene.lyrics.readRange(0), 'late data'); scene.dispose(); return request; }}><Text>Read then dispose</Text></View>
  </View>;
}
mount(App);
