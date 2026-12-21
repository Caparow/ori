import { BaboonCodecContext } from '../../../BaboonSharedRuntime';
import { In as searchquery_In } from './searchquery/in';
import { Out as searchquery_Out } from './searchquery/out';
import { In as searchread_In } from './searchread/in';
import { Out as searchread_Out } from './searchread/out';
export declare class SearchServiceClient {
    private readonly transportUeba;
    private readonly transportJson;
    constructor(transportUeba: (service: string, method: string, data: Uint8Array) => Promise<Uint8Array>, transportJson: (service: string, method: string, data: string) => Promise<string>);
    searchQuery(arg: searchquery_In, ctx?: BaboonCodecContext): Promise<searchquery_Out>;
    searchQueryJson(arg: searchquery_In): Promise<searchquery_Out>;
    searchRead(arg: searchread_In, ctx?: BaboonCodecContext): Promise<searchread_Out>;
    searchReadJson(arg: searchread_In): Promise<searchread_Out>;
}
