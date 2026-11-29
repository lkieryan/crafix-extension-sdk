import { mount, signal, View, Text } from 'nsh';
import { defineConfigurationPage, bindPageEnvironment } from 'crafyx-extension-ui';

const Configuration = defineConfigurationPage(page => {
  bindPageEnvironment(page.environment);
  const message = signal('Connecting to the configuration host');
  page.ready.then(() => message.set('Implement this source’s configuration fields and connect them through page.configuration.'), error => message.set(error.message));
  return <View style={{ padding: 24, gap: 12 }}>
    <Text>{{name}}</Text>
    <Text>{message()}</Text>
    <Text>{`Language: ${page.environment().locale}`}</Text>
  </View>;
});

mount(Configuration);
