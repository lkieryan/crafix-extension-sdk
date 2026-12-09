import { mount, signal, View, Text } from 'nsh';
import { connectConfigurationPage, type ConfigurationDraft } from 'crafyx-extension-ui';

function App() {
  const page = connectConfigurationPage();
  const result = signal('ready');
  const send = async (value: unknown) => {
    try {
      await page.configuration.commit({ displayName: 'Source', enabled: true, publicConfig: value as ConfigurationDraft['publicConfig'] });
      result.set('sent');
    } catch { result.set('rejected'); }
  };
  return <View>
    <Text>{result()}</Text>
    <View onPress={() => send(null)}><Text>Null</Text></View>
    <View onPress={() => send([])}><Text>Array</Text></View>
    <View onPress={() => send({ secret: undefined })}><Text>Undefined</Text></View>
    <View onPress={() => send({ number: Infinity })}><Text>Infinity</Text></View>
    <View onPress={() => { const value: unknown[] = []; value.length = 2; return send(value); }}><Text>Sparse</Text></View>
    <View onPress={() => send({ get value() { return 'accessors are not JSON data'; } })}><Text>Getter</Text></View>
    <View onPress={() => { const value: Record<string, unknown> = {}; value.self = value; return send(value); }}><Text>Cycle</Text></View>
    <View onPress={() => send({ huge: 'a'.repeat(256 * 1024) })}><Text>Oversized</Text></View>
  </View>;
}
mount(App);
