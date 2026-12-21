import { type BaboonMethodId, type IBaboonJsonService, type IBaboonUebaService } from '../../../BaboonSharedRuntime';
import { BaboonCodecContext } from '../../../BaboonSharedRuntime';
import { type ProjectService } from './service';
export declare function invokeJson_ProjectService(method: BaboonMethodId, data: string, impl: ProjectService, ctx: BaboonCodecContext): Promise<string>;
export declare function invokeUeba_ProjectService(method: BaboonMethodId, data: Uint8Array, impl: ProjectService, ctx: BaboonCodecContext): Promise<Uint8Array>;
export declare class ProjectServiceJsonService implements IBaboonJsonService<Promise<string>> {
    readonly serviceName = "ProjectService";
    private readonly impl;
    constructor(impl: ProjectService);
    invoke(method: BaboonMethodId, data: string, ctx: BaboonCodecContext): Promise<string>;
}
export declare class ProjectServiceUebaService implements IBaboonUebaService<Promise<Uint8Array>> {
    readonly serviceName = "ProjectService";
    private readonly impl;
    constructor(impl: ProjectService);
    invoke(method: BaboonMethodId, data: Uint8Array, ctx: BaboonCodecContext): Promise<Uint8Array>;
}
