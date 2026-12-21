import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext} from '../../../BaboonSharedRuntime'
import {In as getversioninfo_In, In_JsonCodec as getversioninfo_In_JsonCodec, In_UEBACodec as getversioninfo_In_UEBACodec} from './getversioninfo/in'
import {Out as getversioninfo_Out, Out_JsonCodec as getversioninfo_Out_JsonCodec, Out_UEBACodec as getversioninfo_Out_UEBACodec} from './getversioninfo/out'
import {In as settings_In, In_JsonCodec as settings_In_JsonCodec, In_UEBACodec as settings_In_UEBACodec} from './settings/in'
import {Out as settings_Out, Out_JsonCodec as settings_Out_JsonCodec, Out_UEBACodec as settings_Out_UEBACodec} from './settings/out'
import {In as streams_In, In_JsonCodec as streams_In_JsonCodec, In_UEBACodec as streams_In_UEBACodec} from './streams/in'
import {Out as streams_Out, Out_JsonCodec as streams_Out_JsonCodec, Out_UEBACodec as streams_Out_UEBACodec} from './streams/out'

export class StatusServiceClient {
    private readonly transportUeba: (service: string, method: string, data: Uint8Array) => Promise<Uint8Array>
    private readonly transportJson: (service: string, method: string, data: string) => Promise<string>

    constructor(transportUeba: (service: string, method: string, data: Uint8Array) => Promise<Uint8Array>, transportJson: (service: string, method: string, data: string) => Promise<string>) {
        this.transportUeba = transportUeba;
        this.transportJson = transportJson;
    }

    public async getVersionInfo(arg: getversioninfo_In, ctx: BaboonCodecContext = BaboonCodecContext.Default): Promise<getversioninfo_Out> {
        const writer = new BaboonBinWriter();
        getversioninfo_In_UEBACodec.instance.encode(ctx, arg, writer);;
        const resp = await this.transportUeba("StatusService", "getVersionInfo", writer.toBytes());
        return getversioninfo_Out_UEBACodec.instance.decode(ctx, new BaboonBinReader(resp));
    }
    
    public async getVersionInfoJson(arg: getversioninfo_In): Promise<getversioninfo_Out> {
        const encoded = JSON.stringify(getversioninfo_In_JsonCodec.instance.encode(BaboonCodecContext.Default, arg));
        const resp = await this.transportJson("StatusService", "getVersionInfo", encoded);
        return getversioninfo_Out_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(resp)) as getversioninfo_Out;
    }
    
    public async settings(arg: settings_In, ctx: BaboonCodecContext = BaboonCodecContext.Default): Promise<settings_Out> {
        const writer = new BaboonBinWriter();
        settings_In_UEBACodec.instance.encode(ctx, arg, writer);;
        const resp = await this.transportUeba("StatusService", "settings", writer.toBytes());
        return settings_Out_UEBACodec.instance.decode(ctx, new BaboonBinReader(resp));
    }
    
    public async settingsJson(arg: settings_In): Promise<settings_Out> {
        const encoded = JSON.stringify(settings_In_JsonCodec.instance.encode(BaboonCodecContext.Default, arg));
        const resp = await this.transportJson("StatusService", "settings", encoded);
        return settings_Out_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(resp)) as settings_Out;
    }
    
    public async streams(arg: streams_In, ctx: BaboonCodecContext = BaboonCodecContext.Default): Promise<streams_Out> {
        const writer = new BaboonBinWriter();
        streams_In_UEBACodec.instance.encode(ctx, arg, writer);;
        const resp = await this.transportUeba("StatusService", "streams", writer.toBytes());
        return streams_Out_UEBACodec.instance.decode(ctx, new BaboonBinReader(resp));
    }
    
    public async streamsJson(arg: streams_In): Promise<streams_Out> {
        const encoded = JSON.stringify(streams_In_JsonCodec.instance.encode(BaboonCodecContext.Default, arg));
        const resp = await this.transportJson("StatusService", "streams", encoded);
        return streams_Out_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(resp)) as streams_Out;
    }
}