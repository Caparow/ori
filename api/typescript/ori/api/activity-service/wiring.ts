import {type BaboonMethodId, type IBaboonJsonService, type IBaboonUebaService} from '../../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonWiringException} from '../../../BaboonSharedRuntime'
import {In_JsonCodec as recap_In_JsonCodec, In_UEBACodec as recap_In_UEBACodec} from './recap/in'
import {Out_JsonCodec as recap_Out_JsonCodec, Out_UEBACodec as recap_Out_UEBACodec} from './recap/out'
import {type ActivityService} from './service'
import {In_JsonCodec as timeline_In_JsonCodec, In_UEBACodec as timeline_In_UEBACodec} from './timeline/in'
import {Out_JsonCodec as timeline_Out_JsonCodec, Out_UEBACodec as timeline_Out_UEBACodec} from './timeline/out'

export async function invokeJson_ActivityService(
    method: BaboonMethodId,
    data: string,
    impl: ActivityService,
    ctx: BaboonCodecContext
): Promise<string> {
    switch (method.methodName) {
        case "recap": {
            const decoded = recap_In_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(data));
            const result = await impl.recap(decoded);
            return JSON.stringify(recap_Out_JsonCodec.instance.encode(BaboonCodecContext.Default, result));
        }
        case "timeline": {
            const decoded = timeline_In_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(data));
            const result = await impl.timeline(decoded);
            return JSON.stringify(timeline_Out_JsonCodec.instance.encode(BaboonCodecContext.Default, result));
        }
        default:
            throw new BaboonWiringException({ tag: 'NoMatchingMethod', method });
    }
}

export async function invokeUeba_ActivityService(
    method: BaboonMethodId,
    data: Uint8Array,
    impl: ActivityService,
    ctx: BaboonCodecContext
): Promise<Uint8Array> {
    switch (method.methodName) {
        case "recap": {
            const reader = new BaboonBinReader(data);
            const decoded = recap_In_UEBACodec.instance.decode(ctx, reader);
            const result = await impl.recap(decoded);
            const writer = new BaboonBinWriter();
            recap_Out_UEBACodec.instance.encode(ctx, result, writer);
            return writer.toBytes();
        }
        case "timeline": {
            const reader = new BaboonBinReader(data);
            const decoded = timeline_In_UEBACodec.instance.decode(ctx, reader);
            const result = await impl.timeline(decoded);
            const writer = new BaboonBinWriter();
            timeline_Out_UEBACodec.instance.encode(ctx, result, writer);
            return writer.toBytes();
        }
        default:
            throw new BaboonWiringException({ tag: 'NoMatchingMethod', method });
    }
}

export class ActivityServiceJsonService implements IBaboonJsonService<Promise<string>> {
    readonly serviceName = "ActivityService";
    private readonly impl: ActivityService;
    

    constructor(impl: ActivityService) {
        this.impl = impl;
    }

    invoke(method: BaboonMethodId, data: string, ctx: BaboonCodecContext): Promise<string> {
        return invokeJson_ActivityService(method, data, this.impl, ctx);
    }
}

export class ActivityServiceUebaService implements IBaboonUebaService<Promise<Uint8Array>> {
    readonly serviceName = "ActivityService";
    private readonly impl: ActivityService;
    

    constructor(impl: ActivityService) {
        this.impl = impl;
    }

    invoke(method: BaboonMethodId, data: Uint8Array, ctx: BaboonCodecContext): Promise<Uint8Array> {
        return invokeUeba_ActivityService(method, data, this.impl, ctx);
    }
}