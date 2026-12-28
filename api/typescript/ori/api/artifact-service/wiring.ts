import {type BaboonMethodId, type IBaboonJsonService, type IBaboonUebaService} from '../../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonWiringException} from '../../../BaboonSharedRuntime'
import {In_JsonCodec as artifactadd_In_JsonCodec, In_UEBACodec as artifactadd_In_UEBACodec} from './artifactadd/in'
import {Out_JsonCodec as artifactadd_Out_JsonCodec, Out_UEBACodec as artifactadd_Out_UEBACodec} from './artifactadd/out'
import {In_JsonCodec as artifactdelete_In_JsonCodec, In_UEBACodec as artifactdelete_In_UEBACodec} from './artifactdelete/in'
import {Out_JsonCodec as artifactdelete_Out_JsonCodec, Out_UEBACodec as artifactdelete_Out_UEBACodec} from './artifactdelete/out'
import {In_JsonCodec as artifactlink_In_JsonCodec, In_UEBACodec as artifactlink_In_UEBACodec} from './artifactlink/in'
import {Out_JsonCodec as artifactlink_Out_JsonCodec, Out_UEBACodec as artifactlink_Out_UEBACodec} from './artifactlink/out'
import {In_JsonCodec as artifactlist_In_JsonCodec, In_UEBACodec as artifactlist_In_UEBACodec} from './artifactlist/in'
import {Out_JsonCodec as artifactlist_Out_JsonCodec, Out_UEBACodec as artifactlist_Out_UEBACodec} from './artifactlist/out'
import {In_JsonCodec as artifactread_In_JsonCodec, In_UEBACodec as artifactread_In_UEBACodec} from './artifactread/in'
import {Out_JsonCodec as artifactread_Out_JsonCodec, Out_UEBACodec as artifactread_Out_UEBACodec} from './artifactread/out'
import {In_JsonCodec as artifactremove_In_JsonCodec, In_UEBACodec as artifactremove_In_UEBACodec} from './artifactremove/in'
import {Out_JsonCodec as artifactremove_Out_JsonCodec, Out_UEBACodec as artifactremove_Out_UEBACodec} from './artifactremove/out'
import {In_JsonCodec as artifactshow_In_JsonCodec, In_UEBACodec as artifactshow_In_UEBACodec} from './artifactshow/in'
import {Out_JsonCodec as artifactshow_Out_JsonCodec, Out_UEBACodec as artifactshow_Out_UEBACodec} from './artifactshow/out'
import {In_JsonCodec as artifactupdate_In_JsonCodec, In_UEBACodec as artifactupdate_In_UEBACodec} from './artifactupdate/in'
import {Out_JsonCodec as artifactupdate_Out_JsonCodec, Out_UEBACodec as artifactupdate_Out_UEBACodec} from './artifactupdate/out'
import {In_JsonCodec as artifactuploadbegin_In_JsonCodec, In_UEBACodec as artifactuploadbegin_In_UEBACodec} from './artifactuploadbegin/in'
import {Out_JsonCodec as artifactuploadbegin_Out_JsonCodec, Out_UEBACodec as artifactuploadbegin_Out_UEBACodec} from './artifactuploadbegin/out'
import {In_JsonCodec as artifactuploadchunk_In_JsonCodec, In_UEBACodec as artifactuploadchunk_In_UEBACodec} from './artifactuploadchunk/in'
import {Out_JsonCodec as artifactuploadchunk_Out_JsonCodec, Out_UEBACodec as artifactuploadchunk_Out_UEBACodec} from './artifactuploadchunk/out'
import {In_JsonCodec as artifactuploadfinish_In_JsonCodec, In_UEBACodec as artifactuploadfinish_In_UEBACodec} from './artifactuploadfinish/in'
import {Out_JsonCodec as artifactuploadfinish_Out_JsonCodec, Out_UEBACodec as artifactuploadfinish_Out_UEBACodec} from './artifactuploadfinish/out'
import {In_JsonCodec as artifactuploadstatus_In_JsonCodec, In_UEBACodec as artifactuploadstatus_In_UEBACodec} from './artifactuploadstatus/in'
import {Out_JsonCodec as artifactuploadstatus_Out_JsonCodec, Out_UEBACodec as artifactuploadstatus_Out_UEBACodec} from './artifactuploadstatus/out'
import {type ArtifactService} from './service'

export async function invokeJson_ArtifactService(
    method: BaboonMethodId,
    data: string,
    impl: ArtifactService,
    ctx: BaboonCodecContext
): Promise<string> {
    switch (method.methodName) {
        case "artifactAdd": {
            const decoded = artifactadd_In_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(data));
            const result = await impl.artifactAdd(decoded);
            return JSON.stringify(artifactadd_Out_JsonCodec.instance.encode(BaboonCodecContext.Default, result));
        }
        case "artifactUploadBegin": {
            const decoded = artifactuploadbegin_In_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(data));
            const result = await impl.artifactUploadBegin(decoded);
            return JSON.stringify(artifactuploadbegin_Out_JsonCodec.instance.encode(BaboonCodecContext.Default, result));
        }
        case "artifactUploadChunk": {
            const decoded = artifactuploadchunk_In_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(data));
            const result = await impl.artifactUploadChunk(decoded);
            return JSON.stringify(artifactuploadchunk_Out_JsonCodec.instance.encode(BaboonCodecContext.Default, result));
        }
        case "artifactUploadStatus": {
            const decoded = artifactuploadstatus_In_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(data));
            const result = await impl.artifactUploadStatus(decoded);
            return JSON.stringify(artifactuploadstatus_Out_JsonCodec.instance.encode(BaboonCodecContext.Default, result));
        }
        case "artifactUploadFinish": {
            const decoded = artifactuploadfinish_In_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(data));
            const result = await impl.artifactUploadFinish(decoded);
            return JSON.stringify(artifactuploadfinish_Out_JsonCodec.instance.encode(BaboonCodecContext.Default, result));
        }
        case "artifactLink": {
            const decoded = artifactlink_In_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(data));
            const result = await impl.artifactLink(decoded);
            return JSON.stringify(artifactlink_Out_JsonCodec.instance.encode(BaboonCodecContext.Default, result));
        }
        case "artifactUpdate": {
            const decoded = artifactupdate_In_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(data));
            const result = await impl.artifactUpdate(decoded);
            return JSON.stringify(artifactupdate_Out_JsonCodec.instance.encode(BaboonCodecContext.Default, result));
        }
        case "artifactList": {
            const decoded = artifactlist_In_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(data));
            const result = await impl.artifactList(decoded);
            return JSON.stringify(artifactlist_Out_JsonCodec.instance.encode(BaboonCodecContext.Default, result));
        }
        case "artifactShow": {
            const decoded = artifactshow_In_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(data));
            const result = await impl.artifactShow(decoded);
            return JSON.stringify(artifactshow_Out_JsonCodec.instance.encode(BaboonCodecContext.Default, result));
        }
        case "artifactRead": {
            const decoded = artifactread_In_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(data));
            const result = await impl.artifactRead(decoded);
            return JSON.stringify(artifactread_Out_JsonCodec.instance.encode(BaboonCodecContext.Default, result));
        }
        case "artifactDelete": {
            const decoded = artifactdelete_In_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(data));
            const result = await impl.artifactDelete(decoded);
            return JSON.stringify(artifactdelete_Out_JsonCodec.instance.encode(BaboonCodecContext.Default, result));
        }
        case "artifactRemove": {
            const decoded = artifactremove_In_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(data));
            const result = await impl.artifactRemove(decoded);
            return JSON.stringify(artifactremove_Out_JsonCodec.instance.encode(BaboonCodecContext.Default, result));
        }
        default:
            throw new BaboonWiringException({ tag: 'NoMatchingMethod', method });
    }
}

export async function invokeUeba_ArtifactService(
    method: BaboonMethodId,
    data: Uint8Array,
    impl: ArtifactService,
    ctx: BaboonCodecContext
): Promise<Uint8Array> {
    switch (method.methodName) {
        case "artifactAdd": {
            const reader = new BaboonBinReader(data);
            const decoded = artifactadd_In_UEBACodec.instance.decode(ctx, reader);
            const result = await impl.artifactAdd(decoded);
            const writer = new BaboonBinWriter();
            artifactadd_Out_UEBACodec.instance.encode(ctx, result, writer);
            return writer.toBytes();
        }
        case "artifactUploadBegin": {
            const reader = new BaboonBinReader(data);
            const decoded = artifactuploadbegin_In_UEBACodec.instance.decode(ctx, reader);
            const result = await impl.artifactUploadBegin(decoded);
            const writer = new BaboonBinWriter();
            artifactuploadbegin_Out_UEBACodec.instance.encode(ctx, result, writer);
            return writer.toBytes();
        }
        case "artifactUploadChunk": {
            const reader = new BaboonBinReader(data);
            const decoded = artifactuploadchunk_In_UEBACodec.instance.decode(ctx, reader);
            const result = await impl.artifactUploadChunk(decoded);
            const writer = new BaboonBinWriter();
            artifactuploadchunk_Out_UEBACodec.instance.encode(ctx, result, writer);
            return writer.toBytes();
        }
        case "artifactUploadStatus": {
            const reader = new BaboonBinReader(data);
            const decoded = artifactuploadstatus_In_UEBACodec.instance.decode(ctx, reader);
            const result = await impl.artifactUploadStatus(decoded);
            const writer = new BaboonBinWriter();
            artifactuploadstatus_Out_UEBACodec.instance.encode(ctx, result, writer);
            return writer.toBytes();
        }
        case "artifactUploadFinish": {
            const reader = new BaboonBinReader(data);
            const decoded = artifactuploadfinish_In_UEBACodec.instance.decode(ctx, reader);
            const result = await impl.artifactUploadFinish(decoded);
            const writer = new BaboonBinWriter();
            artifactuploadfinish_Out_UEBACodec.instance.encode(ctx, result, writer);
            return writer.toBytes();
        }
        case "artifactLink": {
            const reader = new BaboonBinReader(data);
            const decoded = artifactlink_In_UEBACodec.instance.decode(ctx, reader);
            const result = await impl.artifactLink(decoded);
            const writer = new BaboonBinWriter();
            artifactlink_Out_UEBACodec.instance.encode(ctx, result, writer);
            return writer.toBytes();
        }
        case "artifactUpdate": {
            const reader = new BaboonBinReader(data);
            const decoded = artifactupdate_In_UEBACodec.instance.decode(ctx, reader);
            const result = await impl.artifactUpdate(decoded);
            const writer = new BaboonBinWriter();
            artifactupdate_Out_UEBACodec.instance.encode(ctx, result, writer);
            return writer.toBytes();
        }
        case "artifactList": {
            const reader = new BaboonBinReader(data);
            const decoded = artifactlist_In_UEBACodec.instance.decode(ctx, reader);
            const result = await impl.artifactList(decoded);
            const writer = new BaboonBinWriter();
            artifactlist_Out_UEBACodec.instance.encode(ctx, result, writer);
            return writer.toBytes();
        }
        case "artifactShow": {
            const reader = new BaboonBinReader(data);
            const decoded = artifactshow_In_UEBACodec.instance.decode(ctx, reader);
            const result = await impl.artifactShow(decoded);
            const writer = new BaboonBinWriter();
            artifactshow_Out_UEBACodec.instance.encode(ctx, result, writer);
            return writer.toBytes();
        }
        case "artifactRead": {
            const reader = new BaboonBinReader(data);
            const decoded = artifactread_In_UEBACodec.instance.decode(ctx, reader);
            const result = await impl.artifactRead(decoded);
            const writer = new BaboonBinWriter();
            artifactread_Out_UEBACodec.instance.encode(ctx, result, writer);
            return writer.toBytes();
        }
        case "artifactDelete": {
            const reader = new BaboonBinReader(data);
            const decoded = artifactdelete_In_UEBACodec.instance.decode(ctx, reader);
            const result = await impl.artifactDelete(decoded);
            const writer = new BaboonBinWriter();
            artifactdelete_Out_UEBACodec.instance.encode(ctx, result, writer);
            return writer.toBytes();
        }
        case "artifactRemove": {
            const reader = new BaboonBinReader(data);
            const decoded = artifactremove_In_UEBACodec.instance.decode(ctx, reader);
            const result = await impl.artifactRemove(decoded);
            const writer = new BaboonBinWriter();
            artifactremove_Out_UEBACodec.instance.encode(ctx, result, writer);
            return writer.toBytes();
        }
        default:
            throw new BaboonWiringException({ tag: 'NoMatchingMethod', method });
    }
}

export class ArtifactServiceJsonService implements IBaboonJsonService<Promise<string>> {
    readonly serviceName = "ArtifactService";
    private readonly impl: ArtifactService;
    

    constructor(impl: ArtifactService) {
        this.impl = impl;
    }

    invoke(method: BaboonMethodId, data: string, ctx: BaboonCodecContext): Promise<string> {
        return invokeJson_ArtifactService(method, data, this.impl, ctx);
    }
}

export class ArtifactServiceUebaService implements IBaboonUebaService<Promise<Uint8Array>> {
    readonly serviceName = "ArtifactService";
    private readonly impl: ArtifactService;
    

    constructor(impl: ArtifactService) {
        this.impl = impl;
    }

    invoke(method: BaboonMethodId, data: Uint8Array, ctx: BaboonCodecContext): Promise<Uint8Array> {
        return invokeUeba_ArtifactService(method, data, this.impl, ctx);
    }
}