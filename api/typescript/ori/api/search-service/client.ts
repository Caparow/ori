import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext} from '../../../BaboonSharedRuntime'
import {In as searchquery_In, In_JsonCodec as searchquery_In_JsonCodec, In_UEBACodec as searchquery_In_UEBACodec} from './searchquery/in'
import {Out as searchquery_Out, Out_JsonCodec as searchquery_Out_JsonCodec, Out_UEBACodec as searchquery_Out_UEBACodec} from './searchquery/out'
import {In as searchread_In, In_JsonCodec as searchread_In_JsonCodec, In_UEBACodec as searchread_In_UEBACodec} from './searchread/in'
import {Out as searchread_Out, Out_JsonCodec as searchread_Out_JsonCodec, Out_UEBACodec as searchread_Out_UEBACodec} from './searchread/out'

export class SearchServiceClient {
    private readonly transportUeba: (service: string, method: string, data: Uint8Array) => Promise<Uint8Array>
    private readonly transportJson: (service: string, method: string, data: string) => Promise<string>

    constructor(transportUeba: (service: string, method: string, data: Uint8Array) => Promise<Uint8Array>, transportJson: (service: string, method: string, data: string) => Promise<string>) {
        this.transportUeba = transportUeba;
        this.transportJson = transportJson;
    }

    public async searchQuery(arg: searchquery_In, ctx: BaboonCodecContext = BaboonCodecContext.Default): Promise<searchquery_Out> {
        const writer = new BaboonBinWriter();
        searchquery_In_UEBACodec.instance.encode(ctx, arg, writer);;
        const resp = await this.transportUeba("SearchService", "searchQuery", writer.toBytes());
        return searchquery_Out_UEBACodec.instance.decode(ctx, new BaboonBinReader(resp));
    }
    
    public async searchQueryJson(arg: searchquery_In): Promise<searchquery_Out> {
        const encoded = JSON.stringify(searchquery_In_JsonCodec.instance.encode(BaboonCodecContext.Default, arg));
        const resp = await this.transportJson("SearchService", "searchQuery", encoded);
        return searchquery_Out_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(resp)) as searchquery_Out;
    }
    
    public async searchRead(arg: searchread_In, ctx: BaboonCodecContext = BaboonCodecContext.Default): Promise<searchread_Out> {
        const writer = new BaboonBinWriter();
        searchread_In_UEBACodec.instance.encode(ctx, arg, writer);;
        const resp = await this.transportUeba("SearchService", "searchRead", writer.toBytes());
        return searchread_Out_UEBACodec.instance.decode(ctx, new BaboonBinReader(resp));
    }
    
    public async searchReadJson(arg: searchread_In): Promise<searchread_Out> {
        const encoded = JSON.stringify(searchread_In_JsonCodec.instance.encode(BaboonCodecContext.Default, arg));
        const resp = await this.transportJson("SearchService", "searchRead", encoded);
        return searchread_Out_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(resp)) as searchread_Out;
    }
}