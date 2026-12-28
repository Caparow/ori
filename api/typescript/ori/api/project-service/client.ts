import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext} from '../../../BaboonSharedRuntime'
import {In as projectadd_In, In_JsonCodec as projectadd_In_JsonCodec, In_UEBACodec as projectadd_In_UEBACodec} from './projectadd/in'
import {Out as projectadd_Out, Out_JsonCodec as projectadd_Out_JsonCodec, Out_UEBACodec as projectadd_Out_UEBACodec} from './projectadd/out'
import {In as projectlist_In, In_JsonCodec as projectlist_In_JsonCodec, In_UEBACodec as projectlist_In_UEBACodec} from './projectlist/in'
import {Out as projectlist_Out, Out_JsonCodec as projectlist_Out_JsonCodec, Out_UEBACodec as projectlist_Out_UEBACodec} from './projectlist/out'
import {In as projectremove_In, In_JsonCodec as projectremove_In_JsonCodec, In_UEBACodec as projectremove_In_UEBACodec} from './projectremove/in'
import {Out as projectremove_Out, Out_JsonCodec as projectremove_Out_JsonCodec, Out_UEBACodec as projectremove_Out_UEBACodec} from './projectremove/out'
import {In as projectresolve_In, In_JsonCodec as projectresolve_In_JsonCodec, In_UEBACodec as projectresolve_In_UEBACodec} from './projectresolve/in'
import {Out as projectresolve_Out, Out_JsonCodec as projectresolve_Out_JsonCodec, Out_UEBACodec as projectresolve_Out_UEBACodec} from './projectresolve/out'
import {In as projectstatus_In, In_JsonCodec as projectstatus_In_JsonCodec, In_UEBACodec as projectstatus_In_UEBACodec} from './projectstatus/in'
import {Out as projectstatus_Out, Out_JsonCodec as projectstatus_Out_JsonCodec, Out_UEBACodec as projectstatus_Out_UEBACodec} from './projectstatus/out'

export class ProjectServiceClient {
    private readonly transportUeba: (service: string, method: string, data: Uint8Array) => Promise<Uint8Array>
    private readonly transportJson: (service: string, method: string, data: string) => Promise<string>

    constructor(transportUeba: (service: string, method: string, data: Uint8Array) => Promise<Uint8Array>, transportJson: (service: string, method: string, data: string) => Promise<string>) {
        this.transportUeba = transportUeba;
        this.transportJson = transportJson;
    }

    public async projectAdd(arg: projectadd_In, ctx: BaboonCodecContext = BaboonCodecContext.Default): Promise<projectadd_Out> {
        const writer = new BaboonBinWriter();
        projectadd_In_UEBACodec.instance.encode(ctx, arg, writer);;
        const resp = await this.transportUeba("ProjectService", "projectAdd", writer.toBytes());
        return projectadd_Out_UEBACodec.instance.decode(ctx, new BaboonBinReader(resp));
    }
    
    public async projectAddJson(arg: projectadd_In): Promise<projectadd_Out> {
        const encoded = JSON.stringify(projectadd_In_JsonCodec.instance.encode(BaboonCodecContext.Default, arg));
        const resp = await this.transportJson("ProjectService", "projectAdd", encoded);
        return projectadd_Out_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(resp)) as projectadd_Out;
    }
    
    public async projectRemove(arg: projectremove_In, ctx: BaboonCodecContext = BaboonCodecContext.Default): Promise<projectremove_Out> {
        const writer = new BaboonBinWriter();
        projectremove_In_UEBACodec.instance.encode(ctx, arg, writer);;
        const resp = await this.transportUeba("ProjectService", "projectRemove", writer.toBytes());
        return projectremove_Out_UEBACodec.instance.decode(ctx, new BaboonBinReader(resp));
    }
    
    public async projectRemoveJson(arg: projectremove_In): Promise<projectremove_Out> {
        const encoded = JSON.stringify(projectremove_In_JsonCodec.instance.encode(BaboonCodecContext.Default, arg));
        const resp = await this.transportJson("ProjectService", "projectRemove", encoded);
        return projectremove_Out_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(resp)) as projectremove_Out;
    }
    
    public async projectResolve(arg: projectresolve_In, ctx: BaboonCodecContext = BaboonCodecContext.Default): Promise<projectresolve_Out> {
        const writer = new BaboonBinWriter();
        projectresolve_In_UEBACodec.instance.encode(ctx, arg, writer);;
        const resp = await this.transportUeba("ProjectService", "projectResolve", writer.toBytes());
        return projectresolve_Out_UEBACodec.instance.decode(ctx, new BaboonBinReader(resp));
    }
    
    public async projectResolveJson(arg: projectresolve_In): Promise<projectresolve_Out> {
        const encoded = JSON.stringify(projectresolve_In_JsonCodec.instance.encode(BaboonCodecContext.Default, arg));
        const resp = await this.transportJson("ProjectService", "projectResolve", encoded);
        return projectresolve_Out_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(resp)) as projectresolve_Out;
    }
    
    public async projectList(arg: projectlist_In, ctx: BaboonCodecContext = BaboonCodecContext.Default): Promise<projectlist_Out> {
        const writer = new BaboonBinWriter();
        projectlist_In_UEBACodec.instance.encode(ctx, arg, writer);;
        const resp = await this.transportUeba("ProjectService", "projectList", writer.toBytes());
        return projectlist_Out_UEBACodec.instance.decode(ctx, new BaboonBinReader(resp));
    }
    
    public async projectListJson(arg: projectlist_In): Promise<projectlist_Out> {
        const encoded = JSON.stringify(projectlist_In_JsonCodec.instance.encode(BaboonCodecContext.Default, arg));
        const resp = await this.transportJson("ProjectService", "projectList", encoded);
        return projectlist_Out_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(resp)) as projectlist_Out;
    }
    
    public async projectStatus(arg: projectstatus_In, ctx: BaboonCodecContext = BaboonCodecContext.Default): Promise<projectstatus_Out> {
        const writer = new BaboonBinWriter();
        projectstatus_In_UEBACodec.instance.encode(ctx, arg, writer);;
        const resp = await this.transportUeba("ProjectService", "projectStatus", writer.toBytes());
        return projectstatus_Out_UEBACodec.instance.decode(ctx, new BaboonBinReader(resp));
    }
    
    public async projectStatusJson(arg: projectstatus_In): Promise<projectstatus_Out> {
        const encoded = JSON.stringify(projectstatus_In_JsonCodec.instance.encode(BaboonCodecContext.Default, arg));
        const resp = await this.transportJson("ProjectService", "projectStatus", encoded);
        return projectstatus_Out_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(resp)) as projectstatus_Out;
    }
}