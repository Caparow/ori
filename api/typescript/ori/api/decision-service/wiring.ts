import {type BaboonMethodId, type IBaboonJsonService, type IBaboonUebaService} from '../../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonWiringException} from '../../../BaboonSharedRuntime'
import {type DecisionService} from './service'
import {In_JsonCodec as taskanswer_In_JsonCodec, In_UEBACodec as taskanswer_In_UEBACodec} from './taskanswer/in'
import {Out_JsonCodec as taskanswer_Out_JsonCodec, Out_UEBACodec as taskanswer_Out_UEBACodec} from './taskanswer/out'
import {In_JsonCodec as taskdecisions_In_JsonCodec, In_UEBACodec as taskdecisions_In_UEBACodec} from './taskdecisions/in'
import {Out_JsonCodec as taskdecisions_Out_JsonCodec, Out_UEBACodec as taskdecisions_Out_UEBACodec} from './taskdecisions/out'

export async function invokeJson_DecisionService(
    method: BaboonMethodId,
    data: string,
    impl: DecisionService,
    ctx: BaboonCodecContext
): Promise<string> {
    switch (method.methodName) {
        case "taskDecisions": {
            const decoded = taskdecisions_In_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(data));
            const result = await impl.taskDecisions(decoded);
            return JSON.stringify(taskdecisions_Out_JsonCodec.instance.encode(BaboonCodecContext.Default, result));
        }
        case "taskAnswer": {
            const decoded = taskanswer_In_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(data));
            const result = await impl.taskAnswer(decoded);
            return JSON.stringify(taskanswer_Out_JsonCodec.instance.encode(BaboonCodecContext.Default, result));
        }
        default:
            throw new BaboonWiringException({ tag: 'NoMatchingMethod', method });
    }
}

export async function invokeUeba_DecisionService(
    method: BaboonMethodId,
    data: Uint8Array,
    impl: DecisionService,
    ctx: BaboonCodecContext
): Promise<Uint8Array> {
    switch (method.methodName) {
        case "taskDecisions": {
            const reader = new BaboonBinReader(data);
            const decoded = taskdecisions_In_UEBACodec.instance.decode(ctx, reader);
            const result = await impl.taskDecisions(decoded);
            const writer = new BaboonBinWriter();
            taskdecisions_Out_UEBACodec.instance.encode(ctx, result, writer);
            return writer.toBytes();
        }
        case "taskAnswer": {
            const reader = new BaboonBinReader(data);
            const decoded = taskanswer_In_UEBACodec.instance.decode(ctx, reader);
            const result = await impl.taskAnswer(decoded);
            const writer = new BaboonBinWriter();
            taskanswer_Out_UEBACodec.instance.encode(ctx, result, writer);
            return writer.toBytes();
        }
        default:
            throw new BaboonWiringException({ tag: 'NoMatchingMethod', method });
    }
}

export class DecisionServiceJsonService implements IBaboonJsonService<Promise<string>> {
    readonly serviceName = "DecisionService";
    private readonly impl: DecisionService;
    

    constructor(impl: DecisionService) {
        this.impl = impl;
    }

    invoke(method: BaboonMethodId, data: string, ctx: BaboonCodecContext): Promise<string> {
        return invokeJson_DecisionService(method, data, this.impl, ctx);
    }
}

export class DecisionServiceUebaService implements IBaboonUebaService<Promise<Uint8Array>> {
    readonly serviceName = "DecisionService";
    private readonly impl: DecisionService;
    

    constructor(impl: DecisionService) {
        this.impl = impl;
    }

    invoke(method: BaboonMethodId, data: Uint8Array, ctx: BaboonCodecContext): Promise<Uint8Array> {
        return invokeUeba_DecisionService(method, data, this.impl, ctx);
    }
}