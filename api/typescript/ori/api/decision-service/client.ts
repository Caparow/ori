import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext} from '../../../BaboonSharedRuntime'
import {In as taskanswer_In, In_JsonCodec as taskanswer_In_JsonCodec, In_UEBACodec as taskanswer_In_UEBACodec} from './taskanswer/in'
import {Out as taskanswer_Out, Out_JsonCodec as taskanswer_Out_JsonCodec, Out_UEBACodec as taskanswer_Out_UEBACodec} from './taskanswer/out'
import {In as taskdecisions_In, In_JsonCodec as taskdecisions_In_JsonCodec, In_UEBACodec as taskdecisions_In_UEBACodec} from './taskdecisions/in'
import {Out as taskdecisions_Out, Out_JsonCodec as taskdecisions_Out_JsonCodec, Out_UEBACodec as taskdecisions_Out_UEBACodec} from './taskdecisions/out'

export class DecisionServiceClient {
    private readonly transportUeba: (service: string, method: string, data: Uint8Array) => Promise<Uint8Array>
    private readonly transportJson: (service: string, method: string, data: string) => Promise<string>

    constructor(transportUeba: (service: string, method: string, data: Uint8Array) => Promise<Uint8Array>, transportJson: (service: string, method: string, data: string) => Promise<string>) {
        this.transportUeba = transportUeba;
        this.transportJson = transportJson;
    }

    public async taskDecisions(arg: taskdecisions_In, ctx: BaboonCodecContext = BaboonCodecContext.Default): Promise<taskdecisions_Out> {
        const writer = new BaboonBinWriter();
        taskdecisions_In_UEBACodec.instance.encode(ctx, arg, writer);;
        const resp = await this.transportUeba("DecisionService", "taskDecisions", writer.toBytes());
        return taskdecisions_Out_UEBACodec.instance.decode(ctx, new BaboonBinReader(resp));
    }
    
    public async taskDecisionsJson(arg: taskdecisions_In): Promise<taskdecisions_Out> {
        const encoded = JSON.stringify(taskdecisions_In_JsonCodec.instance.encode(BaboonCodecContext.Default, arg));
        const resp = await this.transportJson("DecisionService", "taskDecisions", encoded);
        return taskdecisions_Out_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(resp)) as taskdecisions_Out;
    }
    
    public async taskAnswer(arg: taskanswer_In, ctx: BaboonCodecContext = BaboonCodecContext.Default): Promise<taskanswer_Out> {
        const writer = new BaboonBinWriter();
        taskanswer_In_UEBACodec.instance.encode(ctx, arg, writer);;
        const resp = await this.transportUeba("DecisionService", "taskAnswer", writer.toBytes());
        return taskanswer_Out_UEBACodec.instance.decode(ctx, new BaboonBinReader(resp));
    }
    
    public async taskAnswerJson(arg: taskanswer_In): Promise<taskanswer_Out> {
        const encoded = JSON.stringify(taskanswer_In_JsonCodec.instance.encode(BaboonCodecContext.Default, arg));
        const resp = await this.transportJson("DecisionService", "taskAnswer", encoded);
        return taskanswer_Out_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(resp)) as taskanswer_Out;
    }
}