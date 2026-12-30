import {In as flowawait_In} from './flowawait/in'
import {Out as flowawait_Out} from './flowawait/out'
import {In as flowbudgetadopt_In} from './flowbudgetadopt/in'
import {Out as flowbudgetadopt_Out} from './flowbudgetadopt/out'
import {In as flowclose_In} from './flowclose/in'
import {Out as flowclose_Out} from './flowclose/out'
import {In as flowlist_In} from './flowlist/in'
import {Out as flowlist_Out} from './flowlist/out'
import {In as flowpassadvance_In} from './flowpassadvance/in'
import {Out as flowpassadvance_Out} from './flowpassadvance/out'
import {In as flowpassassertidle_In} from './flowpassassertidle/in'
import {Out as flowpassassertidle_Out} from './flowpassassertidle/out'
import {In as flowpassfinish_In} from './flowpassfinish/in'
import {Out as flowpassfinish_Out} from './flowpassfinish/out'
import {In as flowpassreserve_In} from './flowpassreserve/in'
import {Out as flowpassreserve_Out} from './flowpassreserve/out'
import {In as flowpause_In} from './flowpause/in'
import {Out as flowpause_Out} from './flowpause/out'
import {In as flowresume_In} from './flowresume/in'
import {Out as flowresume_Out} from './flowresume/out'
import {In as flowstart_In} from './flowstart/in'
import {Out as flowstart_Out} from './flowstart/out'
import {In as flowstartpass_In} from './flowstartpass/in'
import {Out as flowstartpass_Out} from './flowstartpass/out'
import {In as flowstatus_In} from './flowstatus/in'
import {Out as flowstatus_Out} from './flowstatus/out'

export interface FlowService {
    flowList(arg: flowlist_In): Promise<flowlist_Out>;
    flowStatus(arg: flowstatus_In): Promise<flowstatus_Out>;
    flowStart(arg: flowstart_In): Promise<flowstart_Out>;
    flowStartPass(arg: flowstartpass_In): Promise<flowstartpass_Out>;
    flowPause(arg: flowpause_In): Promise<flowpause_Out>;
    flowAwait(arg: flowawait_In): Promise<flowawait_Out>;
    flowResume(arg: flowresume_In): Promise<flowresume_Out>;
    flowClose(arg: flowclose_In): Promise<flowclose_Out>;
    flowBudgetAdopt(arg: flowbudgetadopt_In): Promise<flowbudgetadopt_Out>;
    flowPassReserve(arg: flowpassreserve_In): Promise<flowpassreserve_Out>;
    flowPassFinish(arg: flowpassfinish_In): Promise<flowpassfinish_Out>;
    flowPassAdvance(arg: flowpassadvance_In): Promise<flowpassadvance_Out>;
    flowPassAssertIdle(arg: flowpassassertidle_In): Promise<flowpassassertidle_Out>;
}