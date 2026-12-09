import { mount, signal, token, View, Text } from 'nsh';
import { connectConfigurationPage } from 'crafyx-extension-ui';
import { bindPageEnvironment } from 'crafyx-extension-ui/environment';

declare module 'nsh' { interface Tokens { author: string } }

function App() {
  const page = connectConfigurationPage();
  const appearanceError = bindPageEnvironment(page.environment, { cssVars: { light: { author: '#123456' }, dark: { author: '#654321' } } });
  const result = signal('connecting');
  let actionCount = 0;
  const draft = signal('unsaved draft');
  page.ready.then(() => result.set('ready'), cause => result.set(cause.code ?? 'error'));
  const save = () => page.configuration.commit({ displayName: 'Changed', enabled: true, publicConfig: { url: 'https://example.invalid' } }).then(() => result.set('saved'), cause => result.set(cause.code ?? 'error'));
  return <View>
    <Text>{result()}</Text>
    <Text>{`error ${page.error()?.code ?? "none"}`}</Text>
    <Text>{`theme ${appearanceError() ? "error" : "ready"}`}</Text>
    <Text>{`author ${token("author")}`}</Text>
    <Text>{`background ${token("background")}`}</Text>
    <Text>{`locale ${page.environment().locale}`}</Text>
    <Text>{`name ${page.state().display_name}`}</Text>
    <Text>{draft()}</Text>
    <View onPress={() => { const generation = ++actionCount; return page.setActions([{ id: 'save', label: 'Save source', enabled: true, primary: true, run: () => result.set(`action ran ${generation}`) }]).then(() => result.set('actions ready'), cause => result.set(cause.code)); }}><Text>Actions</Text></View>
    <View onPress={() => { const pending = save(); Promise.resolve().then(() => page.dispose()); return pending; }}><Text>Save then dispose</Text></View>
    <View onPress={save}><Text>Save</Text></View>
    <View onPress={() => { page.dispose(); result.set('disposed'); }}><Text>Dispose</Text></View>
    <View onPress={() => page.setDirty(true).then(() => draft.set('dirty'))}><Text>Dirty</Text></View>
  </View>;
}
function Root() {
  const visible = signal(true);
  return <View>
    <View onPress={() => visible.set(false)}><Text>Unmount</Text></View>
    {visible() ? <App /> : <Text>unmounted</Text>}
  </View>;
}
mount(Root);
