import {type BaboonMethodId, type IBaboonJsonService, type IBaboonUebaService} from '../../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonWiringException} from '../../../BaboonSharedRuntime'
import {In_JsonCodec as projectadd_In_JsonCodec, In_UEBACodec as projectadd_In_UEBACodec} from './projectadd/in'
import {Out_JsonCodec as projectadd_Out_JsonCodec, Out_UEBACodec as projectadd_Out_UEBACodec} from './projectadd/out'
import {In_JsonCodec as projectlist_In_JsonCodec, In_UEBACodec as projectlist_In_UEBACodec} from './projectlist/in'
import {Out_JsonCodec as projectlist_Out_JsonCodec, Out_UEBACodec as projectlist_Out_UEBACodec} from './projectlist/out'
import {In_JsonCodec as projectremove_In_JsonCodec, In_UEBACodec as projectremove_In_UEBACodec} from './projectremove/in'
import {Out_JsonCodec as projectremove_Out_JsonCodec, Out_UEBACodec as projectremove_Out_UEBACodec} from './projectremove/out'
import {In_JsonCodec as projectresolve_In_JsonCodec, In_UEBACodec as projectresolve_In_UEBACodec} from './projectresolve/in'
import {Out_JsonCodec as projectresolve_Out_JsonCodec, Out_UEBACodec as projectresolve_Out_UEBACodec} from './projectresolve/out'
import {In_JsonCodec as projectstatus_In_JsonCodec, In_UEBACodec as projectstatus_In_UEBACodec} from './projectstatus/in'
import {Out_JsonCodec as projectstatus_Out_JsonCodec, Out_UEBACodec as projectstatus_Out_UEBACodec} from './projectstatus/out'
import {type ProjectService} from './service'

export async function invokeJson_ProjectService(
    method: BaboonMethodId,
    data: string,
    impl: ProjectService,
    ctx: BaboonCodecContext
): Promise<string> {
    switch (method.methodName) {
        case "projectAdd": {
            const decoded = projectadd_In_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(data));
            const result = await impl.projectAdd(decoded);
            return JSON.stringify(projectadd_Out_JsonCodec.instance.encode(BaboonCodecContext.Default, result));
        }
        case "projectRemove": {
            const decoded = projectremove_In_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(data));
            const result = await impl.projectRemove(decoded);
            return JSON.stringify(projectremove_Out_JsonCodec.instance.encode(BaboonCodecContext.Default, result));
        }
        case "projectResolve": {
            const decoded = projectresolve_In_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(data));
            const result = await impl.projectResolve(decoded);
            return JSON.stringify(projectresolve_Out_JsonCodec.instance.encode(BaboonCodecContext.Default, result));
        }
        case "projectList": {
            const decoded = projectlist_In_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(data));
            const result = await impl.projectList(decoded);
            return JSON.stringify(projectlist_Out_JsonCodec.instance.encode(BaboonCodecContext.Default, result));
        }
        case "projectStatus": {
            const decoded = projectstatus_In_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(data));
            const result = await impl.projectStatus(decoded);
            return JSON.stringify(projectstatus_Out_JsonCodec.instance.encode(BaboonCodecContext.Default, result));
        }
        default:
            throw new BaboonWiringException({ tag: 'NoMatchingMethod', method });
    }
}

export async function invokeUeba_ProjectService(
    method: BaboonMethodId,
    data: Uint8Array,
    impl: ProjectService,
    ctx: BaboonCodecContext
): Promise<Uint8Array> {
    switch (method.methodName) {
        case "projectAdd": {
            const reader = new BaboonBinReader(data);
            const decoded = projectadd_In_UEBACodec.instance.decode(ctx, reader);
            const result = await impl.projectAdd(decoded);
            const writer = new BaboonBinWriter();
            projectadd_Out_UEBACodec.instance.encode(ctx, result, writer);
            return writer.toBytes();
        }
        case "projectRemove": {
            const reader = new BaboonBinReader(data);
            const decoded = projectremove_In_UEBACodec.instance.decode(ctx, reader);
            const result = await impl.projectRemove(decoded);
            const writer = new BaboonBinWriter();
            projectremove_Out_UEBACodec.instance.encode(ctx, result, writer);
            return writer.toBytes();
        }
        case "projectResolve": {
            const reader = new BaboonBinReader(data);
            const decoded = projectresolve_In_UEBACodec.instance.decode(ctx, reader);
            const result = await impl.projectResolve(decoded);
            const writer = new BaboonBinWriter();
            projectresolve_Out_UEBACodec.instance.encode(ctx, result, writer);
            return writer.toBytes();
        }
        case "projectList": {
            const reader = new BaboonBinReader(data);
            const decoded = projectlist_In_UEBACodec.instance.decode(ctx, reader);
            const result = await impl.projectList(decoded);
            const writer = new BaboonBinWriter();
            projectlist_Out_UEBACodec.instance.encode(ctx, result, writer);
            return writer.toBytes();
        }
        case "projectStatus": {
            const reader = new BaboonBinReader(data);
            const decoded = projectstatus_In_UEBACodec.instance.decode(ctx, reader);
            const result = await impl.projectStatus(decoded);
            const writer = new BaboonBinWriter();
            projectstatus_Out_UEBACodec.instance.encode(ctx, result, writer);
            return writer.toBytes();
        }
        default:
            throw new BaboonWiringException({ tag: 'NoMatchingMethod', method });
    }
}

export class ProjectServiceJsonService implements IBaboonJsonService<Promise<string>> {
    readonly serviceName = "ProjectService";
    private readonly impl: ProjectService;
    

    constructor(impl: ProjectService) {
        this.impl = impl;
    }

    invoke(method: BaboonMethodId, data: string, ctx: BaboonCodecContext): Promise<string> {
        return invokeJson_ProjectService(method, data, this.impl, ctx);
    }
}

export class ProjectServiceUebaService implements IBaboonUebaService<Promise<Uint8Array>> {
    readonly serviceName = "ProjectService";
    private readonly impl: ProjectService;
    

    constructor(impl: ProjectService) {
        this.impl = impl;
    }

    invoke(method: BaboonMethodId, data: Uint8Array, ctx: BaboonCodecContext): Promise<Uint8Array> {
        return invokeUeba_ProjectService(method, data, this.impl, ctx);
    }
}