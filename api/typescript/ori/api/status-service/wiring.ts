import {type BaboonMethodId, type IBaboonJsonService, type IBaboonUebaService} from '../../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonWiringException} from '../../../BaboonSharedRuntime'
import {In_JsonCodec as getversioninfo_In_JsonCodec, In_UEBACodec as getversioninfo_In_UEBACodec} from './getversioninfo/in'
import {Out_JsonCodec as getversioninfo_Out_JsonCodec, Out_UEBACodec as getversioninfo_Out_UEBACodec} from './getversioninfo/out'
import {type StatusService} from './service'
import {In_JsonCodec as settings_In_JsonCodec, In_UEBACodec as settings_In_UEBACodec} from './settings/in'
import {Out_JsonCodec as settings_Out_JsonCodec, Out_UEBACodec as settings_Out_UEBACodec} from './settings/out'
import {In_JsonCodec as streams_In_JsonCodec, In_UEBACodec as streams_In_UEBACodec} from './streams/in'
import {Out_JsonCodec as streams_Out_JsonCodec, Out_UEBACodec as streams_Out_UEBACodec} from './streams/out'

export async function invokeJson_StatusService(
    method: BaboonMethodId,
    data: string,
    impl: StatusService,
    ctx: BaboonCodecContext
): Promise<string> {
    switch (method.methodName) {
        case "getVersionInfo": {
            const decoded = getversioninfo_In_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(data));
            const result = await impl.getVersionInfo(decoded);
            return JSON.stringify(getversioninfo_Out_JsonCodec.instance.encode(BaboonCodecContext.Default, result));
        }
        case "settings": {
            const decoded = settings_In_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(data));
            const result = await impl.settings(decoded);
            return JSON.stringify(settings_Out_JsonCodec.instance.encode(BaboonCodecContext.Default, result));
        }
        case "streams": {
            const decoded = streams_In_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(data));
            const result = await impl.streams(decoded);
            return JSON.stringify(streams_Out_JsonCodec.instance.encode(BaboonCodecContext.Default, result));
        }
        default:
            throw new BaboonWiringException({ tag: 'NoMatchingMethod', method });
    }
}

export async function invokeUeba_StatusService(
    method: BaboonMethodId,
    data: Uint8Array,
    impl: StatusService,
    ctx: BaboonCodecContext
): Promise<Uint8Array> {
    switch (method.methodName) {
        case "getVersionInfo": {
            const reader = new BaboonBinReader(data);
            const decoded = getversioninfo_In_UEBACodec.instance.decode(ctx, reader);
            const result = await impl.getVersionInfo(decoded);
            const writer = new BaboonBinWriter();
            getversioninfo_Out_UEBACodec.instance.encode(ctx, result, writer);
            return writer.toBytes();
        }
        case "settings": {
            const reader = new BaboonBinReader(data);
            const decoded = settings_In_UEBACodec.instance.decode(ctx, reader);
            const result = await impl.settings(decoded);
            const writer = new BaboonBinWriter();
            settings_Out_UEBACodec.instance.encode(ctx, result, writer);
            return writer.toBytes();
        }
        case "streams": {
            const reader = new BaboonBinReader(data);
            const decoded = streams_In_UEBACodec.instance.decode(ctx, reader);
            const result = await impl.streams(decoded);
            const writer = new BaboonBinWriter();
            streams_Out_UEBACodec.instance.encode(ctx, result, writer);
            return writer.toBytes();
        }
        default:
            throw new BaboonWiringException({ tag: 'NoMatchingMethod', method });
    }
}

export class StatusServiceJsonService implements IBaboonJsonService<Promise<string>> {
    readonly serviceName = "StatusService";
    private readonly impl: StatusService;
    

    constructor(impl: StatusService) {
        this.impl = impl;
    }

    invoke(method: BaboonMethodId, data: string, ctx: BaboonCodecContext): Promise<string> {
        return invokeJson_StatusService(method, data, this.impl, ctx);
    }
}

export class StatusServiceUebaService implements IBaboonUebaService<Promise<Uint8Array>> {
    readonly serviceName = "StatusService";
    private readonly impl: StatusService;
    

    constructor(impl: StatusService) {
        this.impl = impl;
    }

    invoke(method: BaboonMethodId, data: Uint8Array, ctx: BaboonCodecContext): Promise<Uint8Array> {
        return invokeUeba_StatusService(method, data, this.impl, ctx);
    }
}