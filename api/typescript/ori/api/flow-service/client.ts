import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext} from '../../../BaboonSharedRuntime'
import {In as flowawait_In, In_JsonCodec as flowawait_In_JsonCodec, In_UEBACodec as flowawait_In_UEBACodec} from './flowawait/in'
import {Out as flowawait_Out, Out_JsonCodec as flowawait_Out_JsonCodec, Out_UEBACodec as flowawait_Out_UEBACodec} from './flowawait/out'
import {In as flowbudgetadopt_In, In_JsonCodec as flowbudgetadopt_In_JsonCodec, In_UEBACodec as flowbudgetadopt_In_UEBACodec} from './flowbudgetadopt/in'
import {Out as flowbudgetadopt_Out, Out_JsonCodec as flowbudgetadopt_Out_JsonCodec, Out_UEBACodec as flowbudgetadopt_Out_UEBACodec} from './flowbudgetadopt/out'
import {In as flowclose_In, In_JsonCodec as flowclose_In_JsonCodec, In_UEBACodec as flowclose_In_UEBACodec} from './flowclose/in'
import {Out as flowclose_Out, Out_JsonCodec as flowclose_Out_JsonCodec, Out_UEBACodec as flowclose_Out_UEBACodec} from './flowclose/out'
import {In as flowlist_In, In_JsonCodec as flowlist_In_JsonCodec, In_UEBACodec as flowlist_In_UEBACodec} from './flowlist/in'
import {Out as flowlist_Out, Out_JsonCodec as flowlist_Out_JsonCodec, Out_UEBACodec as flowlist_Out_UEBACodec} from './flowlist/out'
import {In as flowpassadvance_In, In_JsonCodec as flowpassadvance_In_JsonCodec, In_UEBACodec as flowpassadvance_In_UEBACodec} from './flowpassadvance/in'
import {Out as flowpassadvance_Out, Out_JsonCodec as flowpassadvance_Out_JsonCodec, Out_UEBACodec as flowpassadvance_Out_UEBACodec} from './flowpassadvance/out'
import {In as flowpassassertidle_In, In_JsonCodec as flowpassassertidle_In_JsonCodec, In_UEBACodec as flowpassassertidle_In_UEBACodec} from './flowpassassertidle/in'
import {Out as flowpassassertidle_Out, Out_JsonCodec as flowpassassertidle_Out_JsonCodec, Out_UEBACodec as flowpassassertidle_Out_UEBACodec} from './flowpassassertidle/out'
import {In as flowpassfinish_In, In_JsonCodec as flowpassfinish_In_JsonCodec, In_UEBACodec as flowpassfinish_In_UEBACodec} from './flowpassfinish/in'
import {Out as flowpassfinish_Out, Out_JsonCodec as flowpassfinish_Out_JsonCodec, Out_UEBACodec as flowpassfinish_Out_UEBACodec} from './flowpassfinish/out'
import {In as flowpassreserve_In, In_JsonCodec as flowpassreserve_In_JsonCodec, In_UEBACodec as flowpassreserve_In_UEBACodec} from './flowpassreserve/in'
import {Out as flowpassreserve_Out, Out_JsonCodec as flowpassreserve_Out_JsonCodec, Out_UEBACodec as flowpassreserve_Out_UEBACodec} from './flowpassreserve/out'
import {In as flowpause_In, In_JsonCodec as flowpause_In_JsonCodec, In_UEBACodec as flowpause_In_UEBACodec} from './flowpause/in'
import {Out as flowpause_Out, Out_JsonCodec as flowpause_Out_JsonCodec, Out_UEBACodec as flowpause_Out_UEBACodec} from './flowpause/out'
import {In as flowresume_In, In_JsonCodec as flowresume_In_JsonCodec, In_UEBACodec as flowresume_In_UEBACodec} from './flowresume/in'
import {Out as flowresume_Out, Out_JsonCodec as flowresume_Out_JsonCodec, Out_UEBACodec as flowresume_Out_UEBACodec} from './flowresume/out'
import {In as flowstart_In, In_JsonCodec as flowstart_In_JsonCodec, In_UEBACodec as flowstart_In_UEBACodec} from './flowstart/in'
import {Out as flowstart_Out, Out_JsonCodec as flowstart_Out_JsonCodec, Out_UEBACodec as flowstart_Out_UEBACodec} from './flowstart/out'
import {In as flowstartpass_In, In_JsonCodec as flowstartpass_In_JsonCodec, In_UEBACodec as flowstartpass_In_UEBACodec} from './flowstartpass/in'
import {Out as flowstartpass_Out, Out_JsonCodec as flowstartpass_Out_JsonCodec, Out_UEBACodec as flowstartpass_Out_UEBACodec} from './flowstartpass/out'
import {In as flowstatus_In, In_JsonCodec as flowstatus_In_JsonCodec, In_UEBACodec as flowstatus_In_UEBACodec} from './flowstatus/in'
import {Out as flowstatus_Out, Out_JsonCodec as flowstatus_Out_JsonCodec, Out_UEBACodec as flowstatus_Out_UEBACodec} from './flowstatus/out'

export class FlowServiceClient {
    private readonly transportUeba: (service: string, method: string, data: Uint8Array) => Promise<Uint8Array>
    private readonly transportJson: (service: string, method: string, data: string) => Promise<string>

    constructor(transportUeba: (service: string, method: string, data: Uint8Array) => Promise<Uint8Array>, transportJson: (service: string, method: string, data: string) => Promise<string>) {
        this.transportUeba = transportUeba;
        this.transportJson = transportJson;
    }

    public async flowList(arg: flowlist_In, ctx: BaboonCodecContext = BaboonCodecContext.Default): Promise<flowlist_Out> {
        const writer = new BaboonBinWriter();
        flowlist_In_UEBACodec.instance.encode(ctx, arg, writer);;
        const resp = await this.transportUeba("FlowService", "flowList", writer.toBytes());
        return flowlist_Out_UEBACodec.instance.decode(ctx, new BaboonBinReader(resp));
    }
    
    public async flowListJson(arg: flowlist_In): Promise<flowlist_Out> {
        const encoded = JSON.stringify(flowlist_In_JsonCodec.instance.encode(BaboonCodecContext.Default, arg));
        const resp = await this.transportJson("FlowService", "flowList", encoded);
        return flowlist_Out_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(resp)) as flowlist_Out;
    }
    
    public async flowStatus(arg: flowstatus_In, ctx: BaboonCodecContext = BaboonCodecContext.Default): Promise<flowstatus_Out> {
        const writer = new BaboonBinWriter();
        flowstatus_In_UEBACodec.instance.encode(ctx, arg, writer);;
        const resp = await this.transportUeba("FlowService", "flowStatus", writer.toBytes());
        return flowstatus_Out_UEBACodec.instance.decode(ctx, new BaboonBinReader(resp));
    }
    
    public async flowStatusJson(arg: flowstatus_In): Promise<flowstatus_Out> {
        const encoded = JSON.stringify(flowstatus_In_JsonCodec.instance.encode(BaboonCodecContext.Default, arg));
        const resp = await this.transportJson("FlowService", "flowStatus", encoded);
        return flowstatus_Out_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(resp)) as flowstatus_Out;
    }
    
    public async flowStart(arg: flowstart_In, ctx: BaboonCodecContext = BaboonCodecContext.Default): Promise<flowstart_Out> {
        const writer = new BaboonBinWriter();
        flowstart_In_UEBACodec.instance.encode(ctx, arg, writer);;
        const resp = await this.transportUeba("FlowService", "flowStart", writer.toBytes());
        return flowstart_Out_UEBACodec.instance.decode(ctx, new BaboonBinReader(resp));
    }
    
    public async flowStartJson(arg: flowstart_In): Promise<flowstart_Out> {
        const encoded = JSON.stringify(flowstart_In_JsonCodec.instance.encode(BaboonCodecContext.Default, arg));
        const resp = await this.transportJson("FlowService", "flowStart", encoded);
        return flowstart_Out_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(resp)) as flowstart_Out;
    }
    
    public async flowStartPass(arg: flowstartpass_In, ctx: BaboonCodecContext = BaboonCodecContext.Default): Promise<flowstartpass_Out> {
        const writer = new BaboonBinWriter();
        flowstartpass_In_UEBACodec.instance.encode(ctx, arg, writer);;
        const resp = await this.transportUeba("FlowService", "flowStartPass", writer.toBytes());
        return flowstartpass_Out_UEBACodec.instance.decode(ctx, new BaboonBinReader(resp));
    }
    
    public async flowStartPassJson(arg: flowstartpass_In): Promise<flowstartpass_Out> {
        const encoded = JSON.stringify(flowstartpass_In_JsonCodec.instance.encode(BaboonCodecContext.Default, arg));
        const resp = await this.transportJson("FlowService", "flowStartPass", encoded);
        return flowstartpass_Out_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(resp)) as flowstartpass_Out;
    }
    
    public async flowPause(arg: flowpause_In, ctx: BaboonCodecContext = BaboonCodecContext.Default): Promise<flowpause_Out> {
        const writer = new BaboonBinWriter();
        flowpause_In_UEBACodec.instance.encode(ctx, arg, writer);;
        const resp = await this.transportUeba("FlowService", "flowPause", writer.toBytes());
        return flowpause_Out_UEBACodec.instance.decode(ctx, new BaboonBinReader(resp));
    }
    
    public async flowPauseJson(arg: flowpause_In): Promise<flowpause_Out> {
        const encoded = JSON.stringify(flowpause_In_JsonCodec.instance.encode(BaboonCodecContext.Default, arg));
        const resp = await this.transportJson("FlowService", "flowPause", encoded);
        return flowpause_Out_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(resp)) as flowpause_Out;
    }
    
    public async flowAwait(arg: flowawait_In, ctx: BaboonCodecContext = BaboonCodecContext.Default): Promise<flowawait_Out> {
        const writer = new BaboonBinWriter();
        flowawait_In_UEBACodec.instance.encode(ctx, arg, writer);;
        const resp = await this.transportUeba("FlowService", "flowAwait", writer.toBytes());
        return flowawait_Out_UEBACodec.instance.decode(ctx, new BaboonBinReader(resp));
    }
    
    public async flowAwaitJson(arg: flowawait_In): Promise<flowawait_Out> {
        const encoded = JSON.stringify(flowawait_In_JsonCodec.instance.encode(BaboonCodecContext.Default, arg));
        const resp = await this.transportJson("FlowService", "flowAwait", encoded);
        return flowawait_Out_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(resp)) as flowawait_Out;
    }
    
    public async flowResume(arg: flowresume_In, ctx: BaboonCodecContext = BaboonCodecContext.Default): Promise<flowresume_Out> {
        const writer = new BaboonBinWriter();
        flowresume_In_UEBACodec.instance.encode(ctx, arg, writer);;
        const resp = await this.transportUeba("FlowService", "flowResume", writer.toBytes());
        return flowresume_Out_UEBACodec.instance.decode(ctx, new BaboonBinReader(resp));
    }
    
    public async flowResumeJson(arg: flowresume_In): Promise<flowresume_Out> {
        const encoded = JSON.stringify(flowresume_In_JsonCodec.instance.encode(BaboonCodecContext.Default, arg));
        const resp = await this.transportJson("FlowService", "flowResume", encoded);
        return flowresume_Out_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(resp)) as flowresume_Out;
    }
    
    public async flowClose(arg: flowclose_In, ctx: BaboonCodecContext = BaboonCodecContext.Default): Promise<flowclose_Out> {
        const writer = new BaboonBinWriter();
        flowclose_In_UEBACodec.instance.encode(ctx, arg, writer);;
        const resp = await this.transportUeba("FlowService", "flowClose", writer.toBytes());
        return flowclose_Out_UEBACodec.instance.decode(ctx, new BaboonBinReader(resp));
    }
    
    public async flowCloseJson(arg: flowclose_In): Promise<flowclose_Out> {
        const encoded = JSON.stringify(flowclose_In_JsonCodec.instance.encode(BaboonCodecContext.Default, arg));
        const resp = await this.transportJson("FlowService", "flowClose", encoded);
        return flowclose_Out_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(resp)) as flowclose_Out;
    }
    
    public async flowBudgetAdopt(arg: flowbudgetadopt_In, ctx: BaboonCodecContext = BaboonCodecContext.Default): Promise<flowbudgetadopt_Out> {
        const writer = new BaboonBinWriter();
        flowbudgetadopt_In_UEBACodec.instance.encode(ctx, arg, writer);;
        const resp = await this.transportUeba("FlowService", "flowBudgetAdopt", writer.toBytes());
        return flowbudgetadopt_Out_UEBACodec.instance.decode(ctx, new BaboonBinReader(resp));
    }
    
    public async flowBudgetAdoptJson(arg: flowbudgetadopt_In): Promise<flowbudgetadopt_Out> {
        const encoded = JSON.stringify(flowbudgetadopt_In_JsonCodec.instance.encode(BaboonCodecContext.Default, arg));
        const resp = await this.transportJson("FlowService", "flowBudgetAdopt", encoded);
        return flowbudgetadopt_Out_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(resp)) as flowbudgetadopt_Out;
    }
    
    public async flowPassReserve(arg: flowpassreserve_In, ctx: BaboonCodecContext = BaboonCodecContext.Default): Promise<flowpassreserve_Out> {
        const writer = new BaboonBinWriter();
        flowpassreserve_In_UEBACodec.instance.encode(ctx, arg, writer);;
        const resp = await this.transportUeba("FlowService", "flowPassReserve", writer.toBytes());
        return flowpassreserve_Out_UEBACodec.instance.decode(ctx, new BaboonBinReader(resp));
    }
    
    public async flowPassReserveJson(arg: flowpassreserve_In): Promise<flowpassreserve_Out> {
        const encoded = JSON.stringify(flowpassreserve_In_JsonCodec.instance.encode(BaboonCodecContext.Default, arg));
        const resp = await this.transportJson("FlowService", "flowPassReserve", encoded);
        return flowpassreserve_Out_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(resp)) as flowpassreserve_Out;
    }
    
    public async flowPassFinish(arg: flowpassfinish_In, ctx: BaboonCodecContext = BaboonCodecContext.Default): Promise<flowpassfinish_Out> {
        const writer = new BaboonBinWriter();
        flowpassfinish_In_UEBACodec.instance.encode(ctx, arg, writer);;
        const resp = await this.transportUeba("FlowService", "flowPassFinish", writer.toBytes());
        return flowpassfinish_Out_UEBACodec.instance.decode(ctx, new BaboonBinReader(resp));
    }
    
    public async flowPassFinishJson(arg: flowpassfinish_In): Promise<flowpassfinish_Out> {
        const encoded = JSON.stringify(flowpassfinish_In_JsonCodec.instance.encode(BaboonCodecContext.Default, arg));
        const resp = await this.transportJson("FlowService", "flowPassFinish", encoded);
        return flowpassfinish_Out_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(resp)) as flowpassfinish_Out;
    }
    
    public async flowPassAdvance(arg: flowpassadvance_In, ctx: BaboonCodecContext = BaboonCodecContext.Default): Promise<flowpassadvance_Out> {
        const writer = new BaboonBinWriter();
        flowpassadvance_In_UEBACodec.instance.encode(ctx, arg, writer);;
        const resp = await this.transportUeba("FlowService", "flowPassAdvance", writer.toBytes());
        return flowpassadvance_Out_UEBACodec.instance.decode(ctx, new BaboonBinReader(resp));
    }
    
    public async flowPassAdvanceJson(arg: flowpassadvance_In): Promise<flowpassadvance_Out> {
        const encoded = JSON.stringify(flowpassadvance_In_JsonCodec.instance.encode(BaboonCodecContext.Default, arg));
        const resp = await this.transportJson("FlowService", "flowPassAdvance", encoded);
        return flowpassadvance_Out_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(resp)) as flowpassadvance_Out;
    }
    
    public async flowPassAssertIdle(arg: flowpassassertidle_In, ctx: BaboonCodecContext = BaboonCodecContext.Default): Promise<flowpassassertidle_Out> {
        const writer = new BaboonBinWriter();
        flowpassassertidle_In_UEBACodec.instance.encode(ctx, arg, writer);;
        const resp = await this.transportUeba("FlowService", "flowPassAssertIdle", writer.toBytes());
        return flowpassassertidle_Out_UEBACodec.instance.decode(ctx, new BaboonBinReader(resp));
    }
    
    public async flowPassAssertIdleJson(arg: flowpassassertidle_In): Promise<flowpassassertidle_Out> {
        const encoded = JSON.stringify(flowpassassertidle_In_JsonCodec.instance.encode(BaboonCodecContext.Default, arg));
        const resp = await this.transportJson("FlowService", "flowPassAssertIdle", encoded);
        return flowpassassertidle_Out_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(resp)) as flowpassassertidle_Out;
    }
}