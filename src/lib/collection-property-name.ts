import type { Property } from './contracts.generated';

export function propertyDisplayName(property: Property): string {
  const { type, name } = property.spec;
  return type === 'title' && name === 'Título' ? 'Title' : name;
}
