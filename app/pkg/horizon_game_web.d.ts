/* tslint:disable */
/* eslint-disable */

/**
 * Starts the game once the module is instantiated.
 */
export function start(): void;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly start: () => void;
    readonly ring_core_0_17_14__bn_mul_mont: (a: number, b: number, c: number, d: number, e: number, f: number) => void;
    readonly wasm_bindgen_7001458b2ec9b58d___convert__closures_____invoke___js_sys_ca65d56d3a7dc6c4___Array__web_sys_6fa3a6ed57351a08___features__gen_ResizeObserver__ResizeObserver______true_: (a: number, b: number, c: any, d: any) => void;
    readonly wasm_bindgen_7001458b2ec9b58d___convert__closures_____invoke___wasm_bindgen_7001458b2ec9b58d___JsValue__core_6a51abefd5362b2___result__Result_____wasm_bindgen_7001458b2ec9b58d___JsError___true_: (a: number, b: number, c: any) => [number, number];
    readonly wasm_bindgen_7001458b2ec9b58d___convert__closures_____invoke___wasm_bindgen_7001458b2ec9b58d___sys__JsNullable_wgpu_b00fb72113e915c5___backend__webgpu__webgpu_sys__gen_GpuError__GpuError___core_6a51abefd5362b2___result__Result_____wasm_bindgen_7001458b2ec9b58d___JsError___true_: (a: number, b: number, c: any) => [number, number];
    readonly wasm_bindgen_7001458b2ec9b58d___convert__closures_____invoke___wasm_bindgen_7001458b2ec9b58d___sys__JsNullable_wgpu_b00fb72113e915c5___backend__webgpu__webgpu_sys__gen_GpuError__GpuError___core_6a51abefd5362b2___result__Result_____wasm_bindgen_7001458b2ec9b58d___JsError___true__13: (a: number, b: number, c: any) => [number, number];
    readonly wasm_bindgen_7001458b2ec9b58d___convert__closures_____invoke___wasm_bindgen_7001458b2ec9b58d___sys__JsNullable_wgpu_b00fb72113e915c5___backend__webgpu__webgpu_sys__gen_GpuError__GpuError___core_6a51abefd5362b2___result__Result_____wasm_bindgen_7001458b2ec9b58d___JsError___true__14: (a: number, b: number, c: any) => [number, number];
    readonly wasm_bindgen_7001458b2ec9b58d___convert__closures_____invoke___wasm_bindgen_7001458b2ec9b58d___JsValue______true_: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_7001458b2ec9b58d___convert__closures_____invoke___wasm_bindgen_7001458b2ec9b58d___JsValue______true__10: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_7001458b2ec9b58d___convert__closures_____invoke___wasm_bindgen_7001458b2ec9b58d___JsValue______true__11: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_7001458b2ec9b58d___convert__closures_____invoke___wasm_bindgen_7001458b2ec9b58d___JsValue______true__12: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_7001458b2ec9b58d___convert__closures_____invoke___wasm_bindgen_7001458b2ec9b58d___JsValue______true__4: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_7001458b2ec9b58d___convert__closures_____invoke___wasm_bindgen_7001458b2ec9b58d___JsValue______true__5: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_7001458b2ec9b58d___convert__closures_____invoke___wasm_bindgen_7001458b2ec9b58d___JsValue______true__6: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_7001458b2ec9b58d___convert__closures_____invoke___wasm_bindgen_7001458b2ec9b58d___JsValue______true__9: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_7001458b2ec9b58d___convert__closures_____invoke___wgpu_b00fb72113e915c5___backend__webgpu__webgpu_sys__gen_GpuDeviceLostInfo__GpuDeviceLostInfo______true_: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_7001458b2ec9b58d___convert__closures_____invoke_______true_: (a: number, b: number) => void;
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __externref_table_alloc: () => number;
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __wbindgen_exn_store: (a: number) => void;
    readonly __wbindgen_destroy_closure: (a: number, b: number) => void;
    readonly __externref_table_dealloc: (a: number) => void;
    readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
 * Instantiates the given `module`, which can either be bytes or
 * a precompiled `WebAssembly.Module`.
 *
 * @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
 *
 * @returns {InitOutput}
 */
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
 * If `module_or_path` is {RequestInfo} or {URL}, makes a request and
 * for everything else, calls `WebAssembly.instantiate` directly.
 *
 * @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
 *
 * @returns {Promise<InitOutput>}
 */
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
