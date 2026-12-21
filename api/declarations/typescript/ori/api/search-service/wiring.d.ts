import { type BaboonMethodId, type IBaboonJsonService, type IBaboonUebaService } from '../../../BaboonSharedRuntime';
import { BaboonCodecContext } from '../../../BaboonSharedRuntime';
import { type SearchService } from './service';
export declare function invokeJson_SearchService(method: BaboonMethodId, data: string, impl: SearchService, ctx: BaboonCodecContext): Promise<string>;
export declare function invokeUeba_SearchService(method: BaboonMethodId, data: Uint8Array, impl: SearchService, ctx: BaboonCodecContext): Promise<Uint8Array>;
export declare class SearchServiceJsonService implements IBaboonJsonService<Promise<string>> {
    readonly serviceName = "SearchService";
    private readonly impl;
    constructor(impl: SearchService);
    invoke(method: BaboonMethodId, data: string, ctx: BaboonCodecContext): Promise<string>;
}
export declare class SearchServiceUebaService implements IBaboonUebaService<Promise<Uint8Array>> {
    readonly serviceName = "SearchService";
    private readonly impl;
    constructor(impl: SearchService);
    invoke(method: BaboonMethodId, data: Uint8Array, ctx: BaboonCodecContext): Promise<Uint8Array>;
}
