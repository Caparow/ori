import { type BaboonMethodId, type IBaboonJsonService, type IBaboonUebaService } from '../../../BaboonSharedRuntime';
import { BaboonCodecContext } from '../../../BaboonSharedRuntime';
import { type ArtifactService } from './service';
export declare function invokeJson_ArtifactService(method: BaboonMethodId, data: string, impl: ArtifactService, ctx: BaboonCodecContext): Promise<string>;
export declare function invokeUeba_ArtifactService(method: BaboonMethodId, data: Uint8Array, impl: ArtifactService, ctx: BaboonCodecContext): Promise<Uint8Array>;
export declare class ArtifactServiceJsonService implements IBaboonJsonService<Promise<string>> {
    readonly serviceName = "ArtifactService";
    private readonly impl;
    constructor(impl: ArtifactService);
    invoke(method: BaboonMethodId, data: string, ctx: BaboonCodecContext): Promise<string>;
}
export declare class ArtifactServiceUebaService implements IBaboonUebaService<Promise<Uint8Array>> {
    readonly serviceName = "ArtifactService";
    private readonly impl;
    constructor(impl: ArtifactService);
    invoke(method: BaboonMethodId, data: Uint8Array, ctx: BaboonCodecContext): Promise<Uint8Array>;
}
