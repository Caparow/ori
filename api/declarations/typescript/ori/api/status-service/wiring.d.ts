import { type BaboonMethodId, type IBaboonJsonService, type IBaboonUebaService } from '../../../BaboonSharedRuntime';
import { BaboonCodecContext } from '../../../BaboonSharedRuntime';
import { type StatusService } from './service';
export declare function invokeJson_StatusService(method: BaboonMethodId, data: string, impl: StatusService, ctx: BaboonCodecContext): Promise<string>;
export declare function invokeUeba_StatusService(method: BaboonMethodId, data: Uint8Array, impl: StatusService, ctx: BaboonCodecContext): Promise<Uint8Array>;
export declare class StatusServiceJsonService implements IBaboonJsonService<Promise<string>> {
    readonly serviceName = "StatusService";
    private readonly impl;
    constructor(impl: StatusService);
    invoke(method: BaboonMethodId, data: string, ctx: BaboonCodecContext): Promise<string>;
}
export declare class StatusServiceUebaService implements IBaboonUebaService<Promise<Uint8Array>> {
    readonly serviceName = "StatusService";
    private readonly impl;
    constructor(impl: StatusService);
    invoke(method: BaboonMethodId, data: Uint8Array, ctx: BaboonCodecContext): Promise<Uint8Array>;
}
