import {type BaboonMethodId, type IBaboonJsonService, type IBaboonUebaService} from '../../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonWiringException} from '../../../BaboonSharedRuntime'
import {In_JsonCodec as searchquery_In_JsonCodec, In_UEBACodec as searchquery_In_UEBACodec} from './searchquery/in'
import {Out_JsonCodec as searchquery_Out_JsonCodec, Out_UEBACodec as searchquery_Out_UEBACodec} from './searchquery/out'
import {In_JsonCodec as searchread_In_JsonCodec, In_UEBACodec as searchread_In_UEBACodec} from './searchread/in'
import {Out_JsonCodec as searchread_Out_JsonCodec, Out_UEBACodec as searchread_Out_UEBACodec} from './searchread/out'
import {type SearchService} from './service'

export async function invokeJson_SearchService(
    method: BaboonMethodId,
    data: string,
    impl: SearchService,
    ctx: BaboonCodecContext
): Promise<string> {
    switch (method.methodName) {
        case "searchQuery": {
            const decoded = searchquery_In_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(data));
            const result = await impl.searchQuery(decoded);
            return JSON.stringify(searchquery_Out_JsonCodec.instance.encode(BaboonCodecContext.Default, result));
        }
        case "searchRead": {
            const decoded = searchread_In_JsonCodec.instance.decode(BaboonCodecContext.Default, JSON.parse(data));
            const result = await impl.searchRead(decoded);
            return JSON.stringify(searchread_Out_JsonCodec.instance.encode(BaboonCodecContext.Default, result));
        }
        default:
            throw new BaboonWiringException({ tag: 'NoMatchingMethod', method });
    }
}

export async function invokeUeba_SearchService(
    method: BaboonMethodId,
    data: Uint8Array,
    impl: SearchService,
    ctx: BaboonCodecContext
): Promise<Uint8Array> {
    switch (method.methodName) {
        case "searchQuery": {
            const reader = new BaboonBinReader(data);
            const decoded = searchquery_In_UEBACodec.instance.decode(ctx, reader);
            const result = await impl.searchQuery(decoded);
            const writer = new BaboonBinWriter();
            searchquery_Out_UEBACodec.instance.encode(ctx, result, writer);
            return writer.toBytes();
        }
        case "searchRead": {
            const reader = new BaboonBinReader(data);
            const decoded = searchread_In_UEBACodec.instance.decode(ctx, reader);
            const result = await impl.searchRead(decoded);
            const writer = new BaboonBinWriter();
            searchread_Out_UEBACodec.instance.encode(ctx, result, writer);
            return writer.toBytes();
        }
        default:
            throw new BaboonWiringException({ tag: 'NoMatchingMethod', method });
    }
}

export class SearchServiceJsonService implements IBaboonJsonService<Promise<string>> {
    readonly serviceName = "SearchService";
    private readonly impl: SearchService;
    

    constructor(impl: SearchService) {
        this.impl = impl;
    }

    invoke(method: BaboonMethodId, data: string, ctx: BaboonCodecContext): Promise<string> {
        return invokeJson_SearchService(method, data, this.impl, ctx);
    }
}

export class SearchServiceUebaService implements IBaboonUebaService<Promise<Uint8Array>> {
    readonly serviceName = "SearchService";
    private readonly impl: SearchService;
    

    constructor(impl: SearchService) {
        this.impl = impl;
    }

    invoke(method: BaboonMethodId, data: Uint8Array, ctx: BaboonCodecContext): Promise<Uint8Array> {
        return invokeUeba_SearchService(method, data, this.impl, ctx);
    }
}