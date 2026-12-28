import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext} from '../../../BaboonSharedRuntime'
import {In as artifactadd_In, In_JsonCodec as artifactadd_In_JsonCodec, In_UEBACodec as artifactadd_In_UEBACodec} from './artifactadd/in'
import {Out as artifactadd_Out, Out_JsonCodec as artifactadd_Out_JsonCodec, Out_UEBACodec as artifactadd_Out_UEBACodec} from './artifactadd/out'
import {In as artifactdelete_In, In_JsonCodec as artifactdelete_In_JsonCodec, In_UEBACodec as artifactdelete_In_UEBACodec} from './artifactdelete/in'
import {Out as artifactdelete_Out, Out_JsonCodec as artifactdelete_Out_JsonCodec, Out_UEBACodec as artifactdelete_Out_UEBACodec} from './artifactdelete/out'
import {In as artifactlink_In, In_JsonCodec as artifactlink_In_JsonCodec, In_UEBACodec as artifactlink_In_UEBACodec} from './artifactlink/in'
import {Out as artifactlink_Out, Out_JsonCodec as artifactlink_Out_JsonCodec, Out_UEBACodec as artifactlink_Out_UEBACodec} from './artifactlink/out'
import {In as artifactlist_In, In_JsonCodec as artifactlist_In_JsonCodec, In_UEBACodec as artifactlist_In_UEBACodec} from './artifactlist/in'
import {Out as artifactlist_Out, Out_JsonCodec as artifactlist_Out_JsonCodec, Out_UEBACodec as artifactlist_Out_UEBACodec} from './artifactlist/out'
import {In as artifactread_In, In_JsonCodec as artifactread_In_JsonCodec, In_UEBACodec as artifactread_In_UEBACodec} from './artifactread/in'
import {Out as artifactread_Out, Out_JsonCodec as artifactread_Out_JsonCodec, Out_UEBACodec as artifactread_Out_UEBACodec} from './artifactread/out'
import {In as artifactremove_In, In_JsonCodec as artifactremove_In_JsonCodec, In_UEBACodec as artifactremove_In_UEBACodec} from './artifactremove/in'
import {Out as artifactremove_Out, Out_JsonCodec as artifactremove_Out_JsonCodec, Out_UEBACodec as artifactremove_Out_UEBACodec} from './artifactremove/out'
import {In as artifactshow_In, In_JsonCodec as artifactshow_In_JsonCodec, In_UEBACodec as artifactshow_In_UEBACodec} from './artifactshow/in'
import {Out as artifactshow_Out, Out_JsonCodec as artifactshow_Out_JsonCodec, Out_UEBACodec as artifactshow_Out_UEBACodec} from './artifactshow/out'
import {In as artifactupdate_In, In_JsonCodec as artifactupdate_In_JsonCodec, In_UEBACodec as artifactupdate_In_UEBACodec} from './artifactupdate/in'
import {Out as artifactupdate_Out, Out_JsonCodec as artifactupdate_Out_JsonCodec, Out_UEBACodec as artifactupdate_Out_UEBACodec} from './artifactupdate/out'
import {In as artifactuploadbegin_In, In_JsonCodec as artifactuploadbegin_In_JsonCodec, In_UEBACodec as artifactuploadbegin_In_UEBACodec} from './artifactuploadbegin/in'
import {Out as artifactuploadbegin_Out, Out_JsonCodec as artifactuploadbegin_Out_JsonCodec, Out_UEBACodec as artifactuploadbegin_Out_UEBACodec} from './artifactuploadbegin/out'
import {In as artifactuploadchunk_In, In_JsonCodec as artifactuploadchunk_In_JsonCodec, In_UEBACodec as artifactuploadchunk_In_UEBACodec} from './artifactuploadchunk/in'
import {Out as artifactuploadchunk_Out, Out_JsonCodec as artifactuploadchunk_Out_JsonCodec, Out_UEBACodec as artifactuploadchunk_Out_UEBACodec} from './artifactuploadchunk/out'
import {In as artifactuploadfinish_In, In_JsonCodec as artifactuploadfinish_In_JsonCodec, In_UEBACodec as artifactuploadfinish_In_UEBACodec} from './artifactuploadfinish/in'
import {Out as artifactuploadfinish_Out, Out_JsonCodec as artifactuploadfinish_Out_JsonCodec, Out_UEBACodec as artifactuploadfinish_Out_UEBACodec} from './artifactuploadfinish/out'
import {In as artifactuploadstatus_In, In_JsonCodec as artifactuploadstatus_In_JsonCodec, In_UEBACodec as artifactuploadstatus_In_UEBACodec} from './artifactuploadstatus/in'
import {Out as artifactuploadstatus_Out, Out_JsonCodec as artifactuploadstatus_Out_JsonCodec, Out_UEBACodec as artifactuploadstatus_Out_UEBACodec} from './artifactuploadstatus/out'

export class ArtifactServiceClient {
    private readonly transportUeba: (service: string, method: string, data: Uint8Array) => Promise<Uint8Array>
    private readonly transportJson: (service: string, method: string, data: string) => Promise<string>

    constructor(transportUeba: (service: string, method: string, data: Uint8Array) => Promise<Uint8Array>, transportJson: (service: string, method: string, data: string) => Promise<string>) {
        this.transportUeba = transportUeba;
        this.transportJson = transportJson;
    }

    public async artifactAdd(arg: artifactadd_In, ctx: BaboonCodecContext = BaboonCodecContext.Default): Promise<artifactadd_Out> {
        const writer = new BaboonBinWriter();
        artifactadd_In_UEBACodec.instance.encode(ctx, arg, writer);;
        const resp = await this.transportUeba("ArtifactService", "artifactAdd", writer.toBytes());
        return artifactadd_Out_UEBACodec.instance.decode(ctx, new BaboonBinReader(resp));
    }
    
    public async artifactAddJson(arg: artifactadd_In): Promise<artifactadd_Out> {
        const encoded = JSON.stringify(artifactadd_In_JsonCodec.instance.encode(BaboonCodecContext.Default, arg));
        const resp = await this.transportJson("ArtifactService", "artifactAdd", encoded);
        return artifactadd_Out_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(resp)) as artifactadd_Out;
    }
    
    public async artifactUploadBegin(arg: artifactuploadbegin_In, ctx: BaboonCodecContext = BaboonCodecContext.Default): Promise<artifactuploadbegin_Out> {
        const writer = new BaboonBinWriter();
        artifactuploadbegin_In_UEBACodec.instance.encode(ctx, arg, writer);;
        const resp = await this.transportUeba("ArtifactService", "artifactUploadBegin", writer.toBytes());
        return artifactuploadbegin_Out_UEBACodec.instance.decode(ctx, new BaboonBinReader(resp));
    }
    
    public async artifactUploadBeginJson(arg: artifactuploadbegin_In): Promise<artifactuploadbegin_Out> {
        const encoded = JSON.stringify(artifactuploadbegin_In_JsonCodec.instance.encode(BaboonCodecContext.Default, arg));
        const resp = await this.transportJson("ArtifactService", "artifactUploadBegin", encoded);
        return artifactuploadbegin_Out_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(resp)) as artifactuploadbegin_Out;
    }
    
    public async artifactUploadChunk(arg: artifactuploadchunk_In, ctx: BaboonCodecContext = BaboonCodecContext.Default): Promise<artifactuploadchunk_Out> {
        const writer = new BaboonBinWriter();
        artifactuploadchunk_In_UEBACodec.instance.encode(ctx, arg, writer);;
        const resp = await this.transportUeba("ArtifactService", "artifactUploadChunk", writer.toBytes());
        return artifactuploadchunk_Out_UEBACodec.instance.decode(ctx, new BaboonBinReader(resp));
    }
    
    public async artifactUploadChunkJson(arg: artifactuploadchunk_In): Promise<artifactuploadchunk_Out> {
        const encoded = JSON.stringify(artifactuploadchunk_In_JsonCodec.instance.encode(BaboonCodecContext.Default, arg));
        const resp = await this.transportJson("ArtifactService", "artifactUploadChunk", encoded);
        return artifactuploadchunk_Out_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(resp)) as artifactuploadchunk_Out;
    }
    
    public async artifactUploadStatus(arg: artifactuploadstatus_In, ctx: BaboonCodecContext = BaboonCodecContext.Default): Promise<artifactuploadstatus_Out> {
        const writer = new BaboonBinWriter();
        artifactuploadstatus_In_UEBACodec.instance.encode(ctx, arg, writer);;
        const resp = await this.transportUeba("ArtifactService", "artifactUploadStatus", writer.toBytes());
        return artifactuploadstatus_Out_UEBACodec.instance.decode(ctx, new BaboonBinReader(resp));
    }
    
    public async artifactUploadStatusJson(arg: artifactuploadstatus_In): Promise<artifactuploadstatus_Out> {
        const encoded = JSON.stringify(artifactuploadstatus_In_JsonCodec.instance.encode(BaboonCodecContext.Default, arg));
        const resp = await this.transportJson("ArtifactService", "artifactUploadStatus", encoded);
        return artifactuploadstatus_Out_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(resp)) as artifactuploadstatus_Out;
    }
    
    public async artifactUploadFinish(arg: artifactuploadfinish_In, ctx: BaboonCodecContext = BaboonCodecContext.Default): Promise<artifactuploadfinish_Out> {
        const writer = new BaboonBinWriter();
        artifactuploadfinish_In_UEBACodec.instance.encode(ctx, arg, writer);;
        const resp = await this.transportUeba("ArtifactService", "artifactUploadFinish", writer.toBytes());
        return artifactuploadfinish_Out_UEBACodec.instance.decode(ctx, new BaboonBinReader(resp));
    }
    
    public async artifactUploadFinishJson(arg: artifactuploadfinish_In): Promise<artifactuploadfinish_Out> {
        const encoded = JSON.stringify(artifactuploadfinish_In_JsonCodec.instance.encode(BaboonCodecContext.Default, arg));
        const resp = await this.transportJson("ArtifactService", "artifactUploadFinish", encoded);
        return artifactuploadfinish_Out_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(resp)) as artifactuploadfinish_Out;
    }
    
    public async artifactLink(arg: artifactlink_In, ctx: BaboonCodecContext = BaboonCodecContext.Default): Promise<artifactlink_Out> {
        const writer = new BaboonBinWriter();
        artifactlink_In_UEBACodec.instance.encode(ctx, arg, writer);;
        const resp = await this.transportUeba("ArtifactService", "artifactLink", writer.toBytes());
        return artifactlink_Out_UEBACodec.instance.decode(ctx, new BaboonBinReader(resp));
    }
    
    public async artifactLinkJson(arg: artifactlink_In): Promise<artifactlink_Out> {
        const encoded = JSON.stringify(artifactlink_In_JsonCodec.instance.encode(BaboonCodecContext.Default, arg));
        const resp = await this.transportJson("ArtifactService", "artifactLink", encoded);
        return artifactlink_Out_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(resp)) as artifactlink_Out;
    }
    
    public async artifactUpdate(arg: artifactupdate_In, ctx: BaboonCodecContext = BaboonCodecContext.Default): Promise<artifactupdate_Out> {
        const writer = new BaboonBinWriter();
        artifactupdate_In_UEBACodec.instance.encode(ctx, arg, writer);;
        const resp = await this.transportUeba("ArtifactService", "artifactUpdate", writer.toBytes());
        return artifactupdate_Out_UEBACodec.instance.decode(ctx, new BaboonBinReader(resp));
    }
    
    public async artifactUpdateJson(arg: artifactupdate_In): Promise<artifactupdate_Out> {
        const encoded = JSON.stringify(artifactupdate_In_JsonCodec.instance.encode(BaboonCodecContext.Default, arg));
        const resp = await this.transportJson("ArtifactService", "artifactUpdate", encoded);
        return artifactupdate_Out_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(resp)) as artifactupdate_Out;
    }
    
    public async artifactList(arg: artifactlist_In, ctx: BaboonCodecContext = BaboonCodecContext.Default): Promise<artifactlist_Out> {
        const writer = new BaboonBinWriter();
        artifactlist_In_UEBACodec.instance.encode(ctx, arg, writer);;
        const resp = await this.transportUeba("ArtifactService", "artifactList", writer.toBytes());
        return artifactlist_Out_UEBACodec.instance.decode(ctx, new BaboonBinReader(resp));
    }
    
    public async artifactListJson(arg: artifactlist_In): Promise<artifactlist_Out> {
        const encoded = JSON.stringify(artifactlist_In_JsonCodec.instance.encode(BaboonCodecContext.Default, arg));
        const resp = await this.transportJson("ArtifactService", "artifactList", encoded);
        return artifactlist_Out_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(resp)) as artifactlist_Out;
    }
    
    public async artifactShow(arg: artifactshow_In, ctx: BaboonCodecContext = BaboonCodecContext.Default): Promise<artifactshow_Out> {
        const writer = new BaboonBinWriter();
        artifactshow_In_UEBACodec.instance.encode(ctx, arg, writer);;
        const resp = await this.transportUeba("ArtifactService", "artifactShow", writer.toBytes());
        return artifactshow_Out_UEBACodec.instance.decode(ctx, new BaboonBinReader(resp));
    }
    
    public async artifactShowJson(arg: artifactshow_In): Promise<artifactshow_Out> {
        const encoded = JSON.stringify(artifactshow_In_JsonCodec.instance.encode(BaboonCodecContext.Default, arg));
        const resp = await this.transportJson("ArtifactService", "artifactShow", encoded);
        return artifactshow_Out_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(resp)) as artifactshow_Out;
    }
    
    public async artifactRead(arg: artifactread_In, ctx: BaboonCodecContext = BaboonCodecContext.Default): Promise<artifactread_Out> {
        const writer = new BaboonBinWriter();
        artifactread_In_UEBACodec.instance.encode(ctx, arg, writer);;
        const resp = await this.transportUeba("ArtifactService", "artifactRead", writer.toBytes());
        return artifactread_Out_UEBACodec.instance.decode(ctx, new BaboonBinReader(resp));
    }
    
    public async artifactReadJson(arg: artifactread_In): Promise<artifactread_Out> {
        const encoded = JSON.stringify(artifactread_In_JsonCodec.instance.encode(BaboonCodecContext.Default, arg));
        const resp = await this.transportJson("ArtifactService", "artifactRead", encoded);
        return artifactread_Out_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(resp)) as artifactread_Out;
    }
    
    public async artifactDelete(arg: artifactdelete_In, ctx: BaboonCodecContext = BaboonCodecContext.Default): Promise<artifactdelete_Out> {
        const writer = new BaboonBinWriter();
        artifactdelete_In_UEBACodec.instance.encode(ctx, arg, writer);;
        const resp = await this.transportUeba("ArtifactService", "artifactDelete", writer.toBytes());
        return artifactdelete_Out_UEBACodec.instance.decode(ctx, new BaboonBinReader(resp));
    }
    
    public async artifactDeleteJson(arg: artifactdelete_In): Promise<artifactdelete_Out> {
        const encoded = JSON.stringify(artifactdelete_In_JsonCodec.instance.encode(BaboonCodecContext.Default, arg));
        const resp = await this.transportJson("ArtifactService", "artifactDelete", encoded);
        return artifactdelete_Out_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(resp)) as artifactdelete_Out;
    }
    
    public async artifactRemove(arg: artifactremove_In, ctx: BaboonCodecContext = BaboonCodecContext.Default): Promise<artifactremove_Out> {
        const writer = new BaboonBinWriter();
        artifactremove_In_UEBACodec.instance.encode(ctx, arg, writer);;
        const resp = await this.transportUeba("ArtifactService", "artifactRemove", writer.toBytes());
        return artifactremove_Out_UEBACodec.instance.decode(ctx, new BaboonBinReader(resp));
    }
    
    public async artifactRemoveJson(arg: artifactremove_In): Promise<artifactremove_Out> {
        const encoded = JSON.stringify(artifactremove_In_JsonCodec.instance.encode(BaboonCodecContext.Default, arg));
        const resp = await this.transportJson("ArtifactService", "artifactRemove", encoded);
        return artifactremove_Out_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(resp)) as artifactremove_Out;
    }
}