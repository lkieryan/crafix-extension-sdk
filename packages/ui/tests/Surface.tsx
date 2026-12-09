import { mount, signal, Text, View } from 'nsh';
import { defineUiSurface } from 'crafyx-extension-ui';

const Surface = defineUiSurface(surface => {
  const result = signal('connecting');
  surface.ready.then(() => result.set('ready'), cause => result.set(cause.code ?? 'error'));
  const close = () => surface.requestClose().then(() => result.set('close accepted'), cause => result.set(cause.code ?? 'error'));
  return <View>
    <Text>{result()}</Text>
    <Text>{`locale ${surface.environment().locale}`}</Text>
    <Text>{`closed ${surface.closed() ?? 'none'}`}</Text>
    <Text>{`error ${surface.error()?.code ?? 'none'}`}</Text>
    <Text>{`frozen ${Object.isFrozen(surface.environment()) && Object.isFrozen(surface.environment().theme)}`}</Text>
    <View onPress={close}><Text>Close</Text></View>
    <View onPress={() => { const pending = close(); Promise.resolve().then(() => surface.dispose()); return pending; }}><Text>Close then dispose</Text></View>
    <View onPress={() => { surface.dispose(); result.set('disposed'); }}><Text>Dispose</Text></View>
  </View>;
});

function Root() {
  const visible = signal(true);
  return <View>
    <View onPress={() => visible.set(false)}><Text>Unmount</Text></View>
    {visible() ? <Surface /> : <Text>unmounted</Text>}
  </View>;
}
mount(Root);
