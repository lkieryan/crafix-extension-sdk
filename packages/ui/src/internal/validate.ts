import { maxMessageBytes } from './generated/constants';
import { schemas } from './generated/schemas';
import type { PageBootstrap } from './generated/PageBootstrap';
import type { PageRequest } from './generated/PageRequest';
import type { PageResponse } from './generated/PageResponse';
import type { PageEvent } from './generated/PageEvent';
import type { UiSurfaceBootstrap } from './generated/UiSurfaceBootstrap';
import type { UiSurfaceRequest } from './generated/UiSurfaceRequest';
import type { UiSurfaceResponse } from './generated/UiSurfaceResponse';
import type { UiSurfaceEvent } from './generated/UiSurfaceEvent';

type Schema = boolean | {
  readonly $ref?: string;
  readonly $defs?: Readonly<Record<string, Schema>>;
  readonly type?: string | readonly string[];
  readonly const?: unknown;
  readonly enum?: readonly unknown[];
  readonly anyOf?: readonly Schema[];
  readonly oneOf?: readonly Schema[];
  readonly properties?: Readonly<Record<string, Schema>>;
  readonly required?: readonly string[];
  readonly additionalProperties?: Schema;
  readonly items?: Schema;
  readonly minimum?: number;
  readonly maximum?: number;
  readonly minLength?: number;
  readonly maxLength?: number;
  readonly minItems?: number;
  readonly maxItems?: number;
};

type Messages = {
  bootstrap: PageBootstrap;
  request: PageRequest;
  response: PageResponse;
  event: PageEvent;
  'surface-bootstrap': UiSurfaceBootstrap;
  'surface-request': UiSurfaceRequest;
  'surface-response': UiSurfaceResponse;
  'surface-event': UiSurfaceEvent;
};

function matches(value: unknown, schema: Schema, definitions: Readonly<Record<string, Schema>>, depth = 0): boolean {
  if (depth > 32 || schema === false) return false;
  if (schema === true) return true;
  if (schema.$ref) {
    const name = schema.$ref.replace('#/$defs/', '');
    const target = definitions[name];
    return target !== undefined && matches(value, target, definitions, depth + 1);
  }
  if ('const' in schema && value !== schema.const) return false;
  if (schema.enum && !schema.enum.includes(value)) return false;
  if (schema.anyOf && !schema.anyOf.some(item => matches(value, item, definitions, depth + 1))) return false;
  if (schema.oneOf && schema.oneOf.filter(item => matches(value, item, definitions, depth + 1)).length !== 1) return false;
  const kind = value === null ? 'null' : Array.isArray(value) ? 'array' : typeof value;
  const types = typeof schema.type === 'string' ? [schema.type] : schema.type;
  if (types && !types.some(type => type === kind || type === 'integer' && kind === 'number' && Number.isSafeInteger(value))) return false;
  if (typeof value === 'number' && (!Number.isFinite(value) || schema.minimum !== undefined && value < schema.minimum || schema.maximum !== undefined && value > schema.maximum)) return false;
  if (typeof value === 'string') { const length = [...value].length; if (schema.minLength !== undefined && length < schema.minLength || schema.maxLength !== undefined && length > schema.maxLength) return false; }
  if (Array.isArray(value)) return !(schema.minItems !== undefined && value.length < schema.minItems || schema.maxItems !== undefined && value.length > schema.maxItems) && (!schema.items || value.every(item => matches(item, schema.items!, definitions, depth + 1)));
  if (kind !== 'object') return true;
  const object = value as Record<string, unknown>;
  if (schema.required?.some(key => !Object.prototype.hasOwnProperty.call(object, key))) return false;
  return Object.entries(object).every(([key, item]) => {
    const property = schema.properties?.[key];
    return property !== undefined ? matches(item, property, definitions, depth + 1)
      : schema.additionalProperties === undefined || matches(item, schema.additionalProperties, definitions, depth + 1);
  });
}

export function parseMessage<K extends keyof Messages>(kind: K, value: unknown): Messages[K] {
  assertJson(value);
  const encoded = JSON.stringify(value);
  if (encoded === undefined || utf8Size(encoded) > maxMessageBytes) throw new Error('Extension page message exceeds the protocol size limit');
  const schema: Schema = schemas[kind];
  if (!matches(value, schema, typeof schema === 'object' ? schema.$defs ?? {} : {})) throw new Error(`Invalid extension page ${kind}`);
  return freeze(JSON.parse(encoded)) as Messages[K];
}

function utf8Size(value: string): number {
  let size = 0;
  for (const point of value) {
    const code = point.codePointAt(0)!;
    size += code <= 0x7f ? 1 : code <= 0x7ff ? 2 : code <= 0xffff ? 3 : 4;
  }
  return size;
}

function assertJson(value: unknown, depth = 0, ancestors = new Set<object>()): void {
  if (depth > 32) throw new Error('Extension page data exceeds the nesting limit');
  if (value === null || typeof value === 'string' || typeof value === 'boolean') return;
  if (typeof value === 'number' && Number.isFinite(value)) return;
  if (typeof value !== 'object' || value === null || ancestors.has(value)) throw new Error('Extension page data must be acyclic JSON');
  const prototype = Object.getPrototypeOf(value);
  if (!Array.isArray(value) && prototype !== Object.prototype && prototype !== null) throw new Error('Extension page data must use plain objects');
  ancestors.add(value);
  if (Object.getOwnPropertySymbols(value).length) throw new Error('Extension page JSON cannot contain symbol keys');
  if (Array.isArray(value) && (Object.keys(value).length !== value.length || Object.keys(value).some((key, index) => key !== String(index)))) throw new Error('Extension page JSON arrays must be dense and contain only indexed values');
  for (const [key, property] of Object.entries(Object.getOwnPropertyDescriptors(value))) {
    if (Array.isArray(value) && key === 'length') continue;
    if (!property.enumerable || !('value' in property)) throw new Error('Extension page JSON cannot contain accessors or hidden properties');
    assertJson(property.value, depth + 1, ancestors);
  }
  ancestors.delete(value);
}

function freeze(value: unknown): unknown {
  if (value !== null && typeof value === 'object') {
    Object.values(value).forEach(freeze);
    Object.freeze(value);
  }
  return value;
}
