import { type BaboonMethodId, type IBaboonJsonService, type IBaboonUebaService } from '../../../BaboonSharedRuntime';
import { BaboonCodecContext } from '../../../BaboonSharedRuntime';
import { type DecisionService } from './service';
export declare function invokeJson_DecisionService(method: BaboonMethodId, data: string, impl: DecisionService, ctx: BaboonCodecContext): Promise<string>;
export declare function invokeUeba_DecisionService(method: BaboonMethodId, data: Uint8Array, impl: DecisionService, ctx: BaboonCodecContext): Promise<Uint8Array>;
export declare class DecisionServiceJsonService implements IBaboonJsonService<Promise<string>> {
    readonly serviceName = "DecisionService";
    private readonly impl;
    constructor(impl: DecisionService);
    invoke(method: BaboonMethodId, data: string, ctx: BaboonCodecContext): Promise<string>;
}
export declare class DecisionServiceUebaService implements IBaboonUebaService<Promise<Uint8Array>> {
    readonly serviceName = "DecisionService";
    private readonly impl;
    constructor(impl: DecisionService);
    invoke(method: BaboonMethodId, data: Uint8Array, ctx: BaboonCodecContext): Promise<Uint8Array>;
}
