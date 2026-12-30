import {type BaboonMethodId, type IBaboonJsonService, type IBaboonUebaService} from '../../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonWiringException} from '../../../BaboonSharedRuntime'
import {In_JsonCodec as flowawait_In_JsonCodec, In_UEBACodec as flowawait_In_UEBACodec} from './flowawait/in'
import {Out_JsonCodec as flowawait_Out_JsonCodec, Out_UEBACodec as flowawait_Out_UEBACodec} from './flowawait/out'
import {In_JsonCodec as flowbudgetadopt_In_JsonCodec, In_UEBACodec as flowbudgetadopt_In_UEBACodec} from './flowbudgetadopt/in'
import {Out_JsonCodec as flowbudgetadopt_Out_JsonCodec, Out_UEBACodec as flowbudgetadopt_Out_UEBACodec} from './flowbudgetadopt/out'
import {In_JsonCodec as flowclose_In_JsonCodec, In_UEBACodec as flowclose_In_UEBACodec} from './flowclose/in'
import {Out_JsonCodec as flowclose_Out_JsonCodec, Out_UEBACodec as flowclose_Out_UEBACodec} from './flowclose/out'
import {In_JsonCodec as flowlist_In_JsonCodec, In_UEBACodec as flowlist_In_UEBACodec} from './flowlist/in'
import {Out_JsonCodec as flowlist_Out_JsonCodec, Out_UEBACodec as flowlist_Out_UEBACodec} from './flowlist/out'
import {In_JsonCodec as flowpassadvance_In_JsonCodec, In_UEBACodec as flowpassadvance_In_UEBACodec} from './flowpassadvance/in'
import {Out_JsonCodec as flowpassadvance_Out_JsonCodec, Out_UEBACodec as flowpassadvance_Out_UEBACodec} from './flowpassadvance/out'
import {In_JsonCodec as flowpassassertidle_In_JsonCodec, In_UEBACodec as flowpassassertidle_In_UEBACodec} from './flowpassassertidle/in'
import {Out_JsonCodec as flowpassassertidle_Out_JsonCodec, Out_UEBACodec as flowpassassertidle_Out_UEBACodec} from './flowpassassertidle/out'
import {In_JsonCodec as flowpassfinish_In_JsonCodec, In_UEBACodec as flowpassfinish_In_UEBACodec} from './flowpassfinish/in'
import {Out_JsonCodec as flowpassfinish_Out_JsonCodec, Out_UEBACodec as flowpassfinish_Out_UEBACodec} from './flowpassfinish/out'
import {In_JsonCodec as flowpassreserve_In_JsonCodec, In_UEBACodec as flowpassreserve_In_UEBACodec} from './flowpassreserve/in'
import {Out_JsonCodec as flowpassreserve_Out_JsonCodec, Out_UEBACodec as flowpassreserve_Out_UEBACodec} from './flowpassreserve/out'
import {In_JsonCodec as flowpause_In_JsonCodec, In_UEBACodec as flowpause_In_UEBACodec} from './flowpause/in'
import {Out_JsonCodec as flowpause_Out_JsonCodec, Out_UEBACodec as flowpause_Out_UEBACodec} from './flowpause/out'
import {In_JsonCodec as flowresume_In_JsonCodec, In_UEBACodec as flowresume_In_UEBACodec} from './flowresume/in'
import {Out_JsonCodec as flowresume_Out_JsonCodec, Out_UEBACodec as flowresume_Out_UEBACodec} from './flowresume/out'
import {In_JsonCodec as flowstart_In_JsonCodec, In_UEBACodec as flowstart_In_UEBACodec} from './flowstart/in'
import {Out_JsonCodec as flowstart_Out_JsonCodec, Out_UEBACodec as flowstart_Out_UEBACodec} from './flowstart/out'
import {In_JsonCodec as flowstartpass_In_JsonCodec, In_UEBACodec as flowstartpass_In_UEBACodec} from './flowstartpass/in'
import {Out_JsonCodec as flowstartpass_Out_JsonCodec, Out_UEBACodec as flowstartpass_Out_UEBACodec} from './flowstartpass/out'
import {In_JsonCodec as flowstatus_In_JsonCodec, In_UEBACodec as flowstatus_In_UEBACodec} from './flowstatus/in'
import {Out_JsonCodec as flowstatus_Out_JsonCodec, Out_UEBACodec as flowstatus_Out_UEBACodec} from './flowstatus/out'
import {type FlowService} from './service'

export async function invokeJson_FlowService(
    method: BaboonMethodId,
    data: string,
    impl: FlowService,
    ctx: BaboonCodecContext
): Promise<string> {
    switch (method.methodName) {
        case "flowList": {
            const decoded = flowlist_In_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(data));
            const result = await impl.flowList(decoded);
            return JSON.stringify(flowlist_Out_JsonCodec.instance.encode(BaboonCodecContext.Default, result));
        }
        case "flowStatus": {
            const decoded = flowstatus_In_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(data));
            const result = await impl.flowStatus(decoded);
            return JSON.stringify(flowstatus_Out_JsonCodec.instance.encode(BaboonCodecContext.Default, result));
        }
        case "flowStart": {
            const decoded = flowstart_In_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(data));
            const result = await impl.flowStart(decoded);
            return JSON.stringify(flowstart_Out_JsonCodec.instance.encode(BaboonCodecContext.Default, result));
        }
        case "flowStartPass": {
            const decoded = flowstartpass_In_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(data));
            const result = await impl.flowStartPass(decoded);
            return JSON.stringify(flowstartpass_Out_JsonCodec.instance.encode(BaboonCodecContext.Default, result));
        }
        case "flowPause": {
            const decoded = flowpause_In_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(data));
            const result = await impl.flowPause(decoded);
            return JSON.stringify(flowpause_Out_JsonCodec.instance.encode(BaboonCodecContext.Default, result));
        }
        case "flowAwait": {
            const decoded = flowawait_In_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(data));
            const result = await impl.flowAwait(decoded);
            return JSON.stringify(flowawait_Out_JsonCodec.instance.encode(BaboonCodecContext.Default, result));
        }
        case "flowResume": {
            const decoded = flowresume_In_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(data));
            const result = await impl.flowResume(decoded);
            return JSON.stringify(flowresume_Out_JsonCodec.instance.encode(BaboonCodecContext.Default, result));
        }
        case "flowClose": {
            const decoded = flowclose_In_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(data));
            const result = await impl.flowClose(decoded);
            return JSON.stringify(flowclose_Out_JsonCodec.instance.encode(BaboonCodecContext.Default, result));
        }
        case "flowBudgetAdopt": {
            const decoded = flowbudgetadopt_In_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(data));
            const result = await impl.flowBudgetAdopt(decoded);
            return JSON.stringify(flowbudgetadopt_Out_JsonCodec.instance.encode(BaboonCodecContext.Default, result));
        }
        case "flowPassReserve": {
            const decoded = flowpassreserve_In_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(data));
            const result = await impl.flowPassReserve(decoded);
            return JSON.stringify(flowpassreserve_Out_JsonCodec.instance.encode(BaboonCodecContext.Default, result));
        }
        case "flowPassFinish": {
            const decoded = flowpassfinish_In_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(data));
            const result = await impl.flowPassFinish(decoded);
            return JSON.stringify(flowpassfinish_Out_JsonCodec.instance.encode(BaboonCodecContext.Default, result));
        }
        case "flowPassAdvance": {
            const decoded = flowpassadvance_In_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(data));
            const result = await impl.flowPassAdvance(decoded);
            return JSON.stringify(flowpassadvance_Out_JsonCodec.instance.encode(BaboonCodecContext.Default, result));
        }
        case "flowPassAssertIdle": {
            const decoded = flowpassassertidle_In_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(data));
            const result = await impl.flowPassAssertIdle(decoded);
            return JSON.stringify(flowpassassertidle_Out_JsonCodec.instance.encode(BaboonCodecContext.Default, result));
        }
        default:
            throw new BaboonWiringException({ tag: 'NoMatchingMethod', method });
    }
}

export async function invokeUeba_FlowService(
    method: BaboonMethodId,
    data: Uint8Array,
    impl: FlowService,
    ctx: BaboonCodecContext
): Promise<Uint8Array> {
    switch (method.methodName) {
        case "flowList": {
            const reader = new BaboonBinReader(data);
            const decoded = flowlist_In_UEBACodec.instance.decode(ctx, reader);
            const result = await impl.flowList(decoded);
            const writer = new BaboonBinWriter();
            flowlist_Out_UEBACodec.instance.encode(ctx, result, writer);
            return writer.toBytes();
        }
        case "flowStatus": {
            const reader = new BaboonBinReader(data);
            const decoded = flowstatus_In_UEBACodec.instance.decode(ctx, reader);
            const result = await impl.flowStatus(decoded);
            const writer = new BaboonBinWriter();
            flowstatus_Out_UEBACodec.instance.encode(ctx, result, writer);
            return writer.toBytes();
        }
        case "flowStart": {
            const reader = new BaboonBinReader(data);
            const decoded = flowstart_In_UEBACodec.instance.decode(ctx, reader);
            const result = await impl.flowStart(decoded);
            const writer = new BaboonBinWriter();
            flowstart_Out_UEBACodec.instance.encode(ctx, result, writer);
            return writer.toBytes();
        }
        case "flowStartPass": {
            const reader = new BaboonBinReader(data);
            const decoded = flowstartpass_In_UEBACodec.instance.decode(ctx, reader);
            const result = await impl.flowStartPass(decoded);
            const writer = new BaboonBinWriter();
            flowstartpass_Out_UEBACodec.instance.encode(ctx, result, writer);
            return writer.toBytes();
        }
        case "flowPause": {
            const reader = new BaboonBinReader(data);
            const decoded = flowpause_In_UEBACodec.instance.decode(ctx, reader);
            const result = await impl.flowPause(decoded);
            const writer = new BaboonBinWriter();
            flowpause_Out_UEBACodec.instance.encode(ctx, result, writer);
            return writer.toBytes();
        }
        case "flowAwait": {
            const reader = new BaboonBinReader(data);
            const decoded = flowawait_In_UEBACodec.instance.decode(ctx, reader);
            const result = await impl.flowAwait(decoded);
            const writer = new BaboonBinWriter();
            flowawait_Out_UEBACodec.instance.encode(ctx, result, writer);
            return writer.toBytes();
        }
        case "flowResume": {
            const reader = new BaboonBinReader(data);
            const decoded = flowresume_In_UEBACodec.instance.decode(ctx, reader);
            const result = await impl.flowResume(decoded);
            const writer = new BaboonBinWriter();
            flowresume_Out_UEBACodec.instance.encode(ctx, result, writer);
            return writer.toBytes();
        }
        case "flowClose": {
            const reader = new BaboonBinReader(data);
            const decoded = flowclose_In_UEBACodec.instance.decode(ctx, reader);
            const result = await impl.flowClose(decoded);
            const writer = new BaboonBinWriter();
            flowclose_Out_UEBACodec.instance.encode(ctx, result, writer);
            return writer.toBytes();
        }
        case "flowBudgetAdopt": {
            const reader = new BaboonBinReader(data);
            const decoded = flowbudgetadopt_In_UEBACodec.instance.decode(ctx, reader);
            const result = await impl.flowBudgetAdopt(decoded);
            const writer = new BaboonBinWriter();
            flowbudgetadopt_Out_UEBACodec.instance.encode(ctx, result, writer);
            return writer.toBytes();
        }
        case "flowPassReserve": {
            const reader = new BaboonBinReader(data);
            const decoded = flowpassreserve_In_UEBACodec.instance.decode(ctx, reader);
            const result = await impl.flowPassReserve(decoded);
            const writer = new BaboonBinWriter();
            flowpassreserve_Out_UEBACodec.instance.encode(ctx, result, writer);
            return writer.toBytes();
        }
        case "flowPassFinish": {
            const reader = new BaboonBinReader(data);
            const decoded = flowpassfinish_In_UEBACodec.instance.decode(ctx, reader);
            const result = await impl.flowPassFinish(decoded);
            const writer = new BaboonBinWriter();
            flowpassfinish_Out_UEBACodec.instance.encode(ctx, result, writer);
            return writer.toBytes();
        }
        case "flowPassAdvance": {
            const reader = new BaboonBinReader(data);
            const decoded = flowpassadvance_In_UEBACodec.instance.decode(ctx, reader);
            const result = await impl.flowPassAdvance(decoded);
            const writer = new BaboonBinWriter();
            flowpassadvance_Out_UEBACodec.instance.encode(ctx, result, writer);
            return writer.toBytes();
        }
        case "flowPassAssertIdle": {
            const reader = new BaboonBinReader(data);
            const decoded = flowpassassertidle_In_UEBACodec.instance.decode(ctx, reader);
            const result = await impl.flowPassAssertIdle(decoded);
            const writer = new BaboonBinWriter();
            flowpassassertidle_Out_UEBACodec.instance.encode(ctx, result, writer);
            return writer.toBytes();
        }
        default:
            throw new BaboonWiringException({ tag: 'NoMatchingMethod', method });
    }
}

export class FlowServiceJsonService implements IBaboonJsonService<Promise<string>> {
    readonly serviceName = "FlowService";
    private readonly impl: FlowService;
    

    constructor(impl: FlowService) {
        this.impl = impl;
    }

    invoke(method: BaboonMethodId, data: string, ctx: BaboonCodecContext): Promise<string> {
        return invokeJson_FlowService(method, data, this.impl, ctx);
    }
}

export class FlowServiceUebaService implements IBaboonUebaService<Promise<Uint8Array>> {
    readonly serviceName = "FlowService";
    private readonly impl: FlowService;
    

    constructor(impl: FlowService) {
        this.impl = impl;
    }

    invoke(method: BaboonMethodId, data: Uint8Array, ctx: BaboonCodecContext): Promise<Uint8Array> {
        return invokeUeba_FlowService(method, data, this.impl, ctx);
    }
}