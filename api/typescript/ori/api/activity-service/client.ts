import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext} from '../../../BaboonSharedRuntime'
import {In as recap_In, In_JsonCodec as recap_In_JsonCodec, In_UEBACodec as recap_In_UEBACodec} from './recap/in'
import {Out as recap_Out, Out_JsonCodec as recap_Out_JsonCodec, Out_UEBACodec as recap_Out_UEBACodec} from './recap/out'
import {In as timeline_In, In_JsonCodec as timeline_In_JsonCodec, In_UEBACodec as timeline_In_UEBACodec} from './timeline/in'
import {Out as timeline_Out, Out_JsonCodec as timeline_Out_JsonCodec, Out_UEBACodec as timeline_Out_UEBACodec} from './timeline/out'

export class ActivityServiceClient {
    private readonly transportUeba: (service: string, method: string, data: Uint8Array) => Promise<Uint8Array>
    private readonly transportJson: (service: string, method: string, data: string) => Promise<string>

    constructor(transportUeba: (service: string, method: string, data: Uint8Array) => Promise<Uint8Array>, transportJson: (service: string, method: string, data: string) => Promise<string>) {
        this.transportUeba = transportUeba;
        this.transportJson = transportJson;
    }

    public async recap(arg: recap_In, ctx: BaboonCodecContext = BaboonCodecContext.Default): Promise<recap_Out> {
        const writer = new BaboonBinWriter();
        recap_In_UEBACodec.instance.encode(ctx, arg, writer);;
        const resp = await this.transportUeba("ActivityService", "recap", writer.toBytes());
        return recap_Out_UEBACodec.instance.decode(ctx, new BaboonBinReader(resp));
    }
    
    public async recapJson(arg: recap_In): Promise<recap_Out> {
        const encoded = JSON.stringify(recap_In_JsonCodec.instance.encode(BaboonCodecContext.Default, arg));
        const resp = await this.transportJson("ActivityService", "recap", encoded);
        return recap_Out_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(resp)) as recap_Out;
    }
    
    public async timeline(arg: timeline_In, ctx: BaboonCodecContext = BaboonCodecContext.Default): Promise<timeline_Out> {
        const writer = new BaboonBinWriter();
        timeline_In_UEBACodec.instance.encode(ctx, arg, writer);;
        const resp = await this.transportUeba("ActivityService", "timeline", writer.toBytes());
        return timeline_Out_UEBACodec.instance.decode(ctx, new BaboonBinReader(resp));
    }
    
    public async timelineJson(arg: timeline_In): Promise<timeline_Out> {
        const encoded = JSON.stringify(timeline_In_JsonCodec.instance.encode(BaboonCodecContext.Default, arg));
        const resp = await this.transportJson("ActivityService", "timeline", encoded);
        return timeline_Out_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(resp)) as timeline_Out;
    }
}