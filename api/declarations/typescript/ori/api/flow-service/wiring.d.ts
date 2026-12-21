import { type BaboonMethodId, type IBaboonJsonService, type IBaboonUebaService } from '../../../BaboonSharedRuntime';
import { BaboonCodecContext } from '../../../BaboonSharedRuntime';
import { type FlowService } from './service';
export declare function invokeJson_FlowService(method: BaboonMethodId, data: string, impl: FlowService, ctx: BaboonCodecContext): Promise<string>;
export declare function invokeUeba_FlowService(method: BaboonMethodId, data: Uint8Array, impl: FlowService, ctx: BaboonCodecContext): Promise<Uint8Array>;
export declare class FlowServiceJsonService implements IBaboonJsonService<Promise<string>> {
    readonly serviceName = "FlowService";
    private readonly impl;
    constructor(impl: FlowService);
    invoke(method: BaboonMethodId, data: string, ctx: BaboonCodecContext): Promise<string>;
}
export declare class FlowServiceUebaService implements IBaboonUebaService<Promise<Uint8Array>> {
    readonly serviceName = "FlowService";
    private readonly impl;
    constructor(impl: FlowService);
    invoke(method: BaboonMethodId, data: Uint8Array, ctx: BaboonCodecContext): Promise<Uint8Array>;
}
