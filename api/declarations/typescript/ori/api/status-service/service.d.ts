import { In as getversioninfo_In } from './getversioninfo/in';
import { Out as getversioninfo_Out } from './getversioninfo/out';
import { In as settings_In } from './settings/in';
import { Out as settings_Out } from './settings/out';
import { In as streams_In } from './streams/in';
import { Out as streams_Out } from './streams/out';
export interface StatusService {
    getVersionInfo(arg: getversioninfo_In): Promise<getversioninfo_Out>;
    settings(arg: settings_In): Promise<settings_Out>;
    streams(arg: streams_In): Promise<streams_Out>;
}
