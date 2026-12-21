import { type BaboonMethodId, type IBaboonJsonService, type IBaboonUebaService } from '../../../BaboonSharedRuntime';
import { BaboonCodecContext } from '../../../BaboonSharedRuntime';
import { type TaskService } from './service';
export declare function invokeJson_TaskService(method: BaboonMethodId, data: string, impl: TaskService, ctx: BaboonCodecContext): Promise<string>;
export declare function invokeUeba_TaskService(method: BaboonMethodId, data: Uint8Array, impl: TaskService, ctx: BaboonCodecContext): Promise<Uint8Array>;
export declare class TaskServiceJsonService implements IBaboonJsonService<Promise<string>> {
    readonly serviceName = "TaskService";
    private readonly impl;
    constructor(impl: TaskService);
    invoke(method: BaboonMethodId, data: string, ctx: BaboonCodecContext): Promise<string>;
}
export declare class TaskServiceUebaService implements IBaboonUebaService<Promise<Uint8Array>> {
    readonly serviceName = "TaskService";
    private readonly impl;
    constructor(impl: TaskService);
    invoke(method: BaboonMethodId, data: Uint8Array, ctx: BaboonCodecContext): Promise<Uint8Array>;
}
