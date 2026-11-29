export type ReadonlySnapshot<T> = T extends readonly (infer Item)[]
  ? readonly ReadonlySnapshot<Item>[]
  : T extends object ? { readonly [Key in keyof T]: ReadonlySnapshot<T[Key]> } : T;
