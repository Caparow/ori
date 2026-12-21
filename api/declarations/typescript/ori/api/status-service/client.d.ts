import { BaboonCodecContext } from '../../../BaboonSharedRuntime';
import { In as getversioninfo_In } from './getversioninfo/in';
import { Out as getversioninfo_Out } from './getversioninfo/out';
import { In as settings_In } from './settings/in';
import { Out as settings_Out } from './settings/out';
import { In as streams_In } from './streams/in';
import { Out as streams_Out } from './streams/out';
export declare class StatusServiceClient {
    private readonly transportUeba;
    private readonly transportJson;
    constructor(transportUeba: (service: string, method: string, data: Uint8Array) => Promise<Uint8Array>, transportJson: (service: string, method: string, data: string) => Promise<string>);
    getVersionInfo(arg: getversioninfo_In, ctx?: BaboonCodecContext): Promise<getversioninfo_Out>;
    getVersionInfoJson(arg: getversioninfo_In): Promise<getversioninfo_Out>;
    settings(arg: settings_In, ctx?: BaboonCodecContext): Promise<settings_Out>;
    settingsJson(arg: settings_In): Promise<settings_Out>;
    streams(arg: streams_In, ctx?: BaboonCodecContext): Promise<streams_Out>;
    streamsJson(arg: streams_In): Promise<streams_Out>;
}
