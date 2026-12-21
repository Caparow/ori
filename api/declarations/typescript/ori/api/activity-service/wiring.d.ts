import { type BaboonMethodId, type IBaboonJsonService, type IBaboonUebaService } from '../../../BaboonSharedRuntime';
import { BaboonCodecContext } from '../../../BaboonSharedRuntime';
import { type ActivityService } from './service';
export declare function invokeJson_ActivityService(method: BaboonMethodId, data: string, impl: ActivityService, ctx: BaboonCodecContext): Promise<string>;
export declare function invokeUeba_ActivityService(method: BaboonMethodId, data: Uint8Array, impl: ActivityService, ctx: BaboonCodecContext): Promise<Uint8Array>;
export declare class ActivityServiceJsonService implements IBaboonJsonService<Promise<string>> {
    readonly serviceName = "ActivityService";
    private readonly impl;
    constructor(impl: ActivityService);
    invoke(method: BaboonMethodId, data: string, ctx: BaboonCodecContext): Promise<string>;
}
export declare class ActivityServiceUebaService implements IBaboonUebaService<Promise<Uint8Array>> {
    readonly serviceName = "ActivityService";
    private readonly impl;
    constructor(impl: ActivityService);
    invoke(method: BaboonMethodId, data: Uint8Array, ctx: BaboonCodecContext): Promise<Uint8Array>;
}
