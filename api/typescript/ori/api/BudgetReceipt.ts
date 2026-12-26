import {type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BaboonInt64, BinTools, Lazy} from '../../BaboonSharedRuntime'

export class BudgetReceipt implements BaboonGeneratedLatest {
    private readonly _taskRevision: bigint | undefined;
    private readonly _project: string;
    private readonly _taskId: string;
    private readonly _key: string | undefined;
    private readonly _receipt: string;
    private readonly _used: bigint;
    private readonly _adopted: bigint;
    private readonly _cap: bigint | undefined;
    private readonly _deadline: string | undefined;
    private readonly _revision: bigint;

    constructor(taskRevision: bigint | undefined, project: string, taskId: string, key: string | undefined, receipt: string, used: bigint, adopted: bigint, cap: bigint | undefined, deadline: string | undefined, revision: bigint) {
        this._taskRevision = taskRevision
        this._project = project
        this._taskId = taskId
        this._key = key
        this._receipt = receipt
        this._used = used
        this._adopted = adopted
        this._cap = cap
        this._deadline = deadline
        this._revision = revision
    }

    public get taskRevision(): bigint | undefined {
        return this._taskRevision;
    }
    public get project(): string {
        return this._project;
    }
    public get taskId(): string {
        return this._taskId;
    }
    public get key(): string | undefined {
        return this._key;
    }
    public get receipt(): string {
        return this._receipt;
    }
    public get used(): bigint {
        return this._used;
    }
    public get adopted(): bigint {
        return this._adopted;
    }
    public get cap(): bigint | undefined {
        return this._cap;
    }
    public get deadline(): string | undefined {
        return this._deadline;
    }
    public get revision(): bigint {
        return this._revision;
    }

    public toJSON(): Record<string, unknown> {
        return {
            taskRevision: this._taskRevision !== undefined ? this._taskRevision : undefined,
            project: this._project,
            taskId: this._taskId,
            key: this._key !== undefined ? this._key : undefined,
            receipt: this._receipt,
            used: this._used,
            adopted: this._adopted,
            cap: this._cap !== undefined ? this._cap : undefined,
            deadline: this._deadline !== undefined ? this._deadline : undefined,
            revision: this._revision
        };
    }

    public with(overrides: {taskRevision?: bigint | undefined; project?: string; taskId?: string; key?: string | undefined; receipt?: string; used?: bigint; adopted?: bigint; cap?: bigint | undefined; deadline?: string | undefined; revision?: bigint}): BudgetReceipt {
        return new BudgetReceipt(
            'taskRevision' in overrides ? overrides.taskRevision! : this._taskRevision,
            'project' in overrides ? overrides.project! : this._project,
            'taskId' in overrides ? overrides.taskId! : this._taskId,
            'key' in overrides ? overrides.key! : this._key,
            'receipt' in overrides ? overrides.receipt! : this._receipt,
            'used' in overrides ? overrides.used! : this._used,
            'adopted' in overrides ? overrides.adopted! : this._adopted,
            'cap' in overrides ? overrides.cap! : this._cap,
            'deadline' in overrides ? overrides.deadline! : this._deadline,
            'revision' in overrides ? overrides.revision! : this._revision
        );
    }

    public static fromPlain(obj: {taskRevision: bigint | undefined; project: string; taskId: string; key: string | undefined; receipt: string; used: bigint; adopted: bigint; cap: bigint | undefined; deadline: string | undefined; revision: bigint}): BudgetReceipt {
        return new BudgetReceipt(
            obj.taskRevision,
            obj.project,
            obj.taskId,
            obj.key,
            obj.receipt,
            obj.used,
            obj.adopted,
            obj.cap,
            obj.deadline,
            obj.revision
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return BudgetReceipt.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return BudgetReceipt.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#BudgetReceipt'
    public baboonTypeIdentifier() {
        return BudgetReceipt.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return BudgetReceipt.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return BudgetReceipt.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return BudgetReceipt.BaboonMinReaderVersions
    }
    public static jsonCodec(): BudgetReceipt_JsonCodec {
        return BudgetReceipt_JsonCodec.instance
    }
    public static binCodec(): BudgetReceipt_UEBACodec {
        return BudgetReceipt_UEBACodec.instance
    }
}

export class BudgetReceipt_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: BudgetReceipt): unknown {
        if (this !== BudgetReceipt_JsonCodec.lazyInstance.value) {
          return BudgetReceipt_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "taskRevision": value.taskRevision === undefined ? null : value.taskRevision.toString(),
            "project": value.project,
            "taskId": value.taskId,
            "key": value.key === undefined ? null : value.key,
            "receipt": value.receipt,
            "used": value.used.toString(),
            "adopted": value.adopted.toString(),
            "cap": value.cap === undefined ? null : value.cap.toString(),
            "deadline": value.deadline === undefined ? null : value.deadline,
            "revision": value.revision.toString(),
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): BudgetReceipt {
        if (this !== BudgetReceipt_JsonCodec .lazyInstance.value) {
            return BudgetReceipt_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new BudgetReceipt (
            obj["taskRevision"] === undefined || obj["taskRevision"] === null ? undefined : obj["taskRevision"] === undefined || obj["taskRevision"] === null ? undefined : BaboonInt64.read(obj["taskRevision"], "i64/u64"),
            obj["project"] as string,
            obj["taskId"] as string,
            obj["key"] === undefined || obj["key"] === null ? undefined : obj["key"] === undefined || obj["key"] === null ? undefined : obj["key"] as string,
            obj["receipt"] as string,
            BaboonInt64.read(obj["used"], "i64/u64"),
            BaboonInt64.read(obj["adopted"], "i64/u64"),
            obj["cap"] === undefined || obj["cap"] === null ? undefined : obj["cap"] === undefined || obj["cap"] === null ? undefined : BaboonInt64.read(obj["cap"], "i64/u64"),
            obj["deadline"] === undefined || obj["deadline"] === null ? undefined : obj["deadline"] === undefined || obj["deadline"] === null ? undefined : obj["deadline"] as string,
            BaboonInt64.read(obj["revision"], "i64/u64"),
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return BudgetReceipt_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return BudgetReceipt_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#BudgetReceipt'
    public baboonTypeIdentifier() {
        return BudgetReceipt_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new BudgetReceipt_JsonCodec())
    public static get instance(): BudgetReceipt_JsonCodec {
        return BudgetReceipt_JsonCodec.lazyInstance.value
    }
}

export class BudgetReceipt_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: BudgetReceipt, writer: BaboonBinWriter): void {
        if (this !== BudgetReceipt_UEBACodec.lazyInstance.value) {
            BudgetReceipt_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.taskRevision === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.taskRevision);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([9, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.project);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.taskId);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.key === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.key);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.receipt);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.used);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.adopted);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.cap === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.cap);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([9, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.deadline === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.deadline);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.revision);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            if (value.taskRevision === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.taskRevision);
            }
            BinTools.writeString(writer, value.project);
            BinTools.writeString(writer, value.taskId);
            if (value.key === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.key);
            }
            BinTools.writeString(writer, value.receipt);
            BinTools.writeI64(writer, value.used);
            BinTools.writeI64(writer, value.adopted);
            if (value.cap === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.cap);
            }
            if (value.deadline === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.deadline);
            }
            BinTools.writeI64(writer, value.revision);
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): BudgetReceipt {
        if (this !== BudgetReceipt_UEBACodec .lazyInstance.value) {
            return BudgetReceipt_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 7);
        if (ctx.useIndices && indexCount !== 7) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const taskRevision = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const project = BinTools.readString(reader);
        const taskId = BinTools.readString(reader);
        const key = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const receipt = BinTools.readString(reader);
        const used = BinTools.readI64(reader);
        const adopted = BinTools.readI64(reader);
        const cap = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const deadline = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const revision = BinTools.readI64(reader);
        return new BudgetReceipt(
            taskRevision,
            project,
            taskId,
            key,
            receipt,
            used,
            adopted,
            cap,
            deadline,
            revision,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return BudgetReceipt_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return BudgetReceipt_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#BudgetReceipt'
    public baboonTypeIdentifier() {
        return BudgetReceipt_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new BudgetReceipt_UEBACodec())
    public static get instance(): BudgetReceipt_UEBACodec {
        return BudgetReceipt_UEBACodec.lazyInstance.value
    }
}